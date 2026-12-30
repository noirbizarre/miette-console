//! Turning the text of a diagnostic into styled lines.

use std::fmt::Display;

use console::Style;

use crate::Theme;
use crate::semantic::{Part, Role, quoted, split};
use crate::text::{Line, sanitize, sanitize_inline};

/// Which part of a report some text belongs to.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Element {
    /// The message of a diagnostic.
    Message,
    /// The message of an error that caused it.
    Cause,
    /// Its help.
    Help,
    /// The text of a label on source code.
    Label,
    /// The footer of the report.
    Footer,
}

/// A piece of formatted text, returned by a [`Formatter`].
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    text: String,
    look: Look,
}

#[derive(Clone, Debug, PartialEq)]
enum Look {
    Inherited,
    Role(Role),
    Style(Style),
}

impl Span {
    /// Text in the style of the element it belongs to.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            look: Look::Inherited,
        }
    }

    /// Text in the style that the theme has for a role, or in backticks without colors.
    pub fn role(role: Role, text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            look: Look::Role(role),
        }
    }

    /// Text in a given style.
    pub fn styled(style: Style, text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            look: Look::Style(style),
        }
    }
}

/// Decides how the text of diagnostics looks.
///
/// Wrapping, indentation and everything around the text stay the same.
///
/// The text may come from anywhere, for instance from a file that the
/// application failed to read. Prefer [`Marked`](crate::Marked) text for what the
/// application itself writes: it needs no guessing, and it does not go through
/// the formatter.
///
/// ```
/// use miette_console::{Element, Formatter, Role, Span};
///
/// /// Shows issue numbers as identifiers.
/// struct Issues;
///
/// impl Formatter for Issues {
///     fn format(&self, text: &str, _: Element) -> Vec<Span> {
///         text.split_inclusive(' ')
///             .map(|word| match word.starts_with('#') {
///                 true => Span::role(Role::Identifier, word),
///                 false => Span::plain(word),
///             })
///             .collect()
///     }
/// }
/// ```
pub trait Formatter: Send + Sync {
    /// Split `text` into spans. It has no terminal sequences, but may have newlines.
    fn format(&self, text: &str, element: Element) -> Vec<Span>;
}

/// A [`Formatter`] that shows text between backticks as [`Role::Code`].
///
/// It is not the default because it applies to all text, whatever its origin.
///
/// Backticks may belong to the text, as in a file name, and removing them would
/// name another file. A line therefore stays as written when backticks follow
/// each other, when their number is odd, or when a letter, a digit or an
/// underscore touches the outer side of a pair.
#[derive(Clone, Copy, Debug, Default)]
pub struct Backticks;

impl Formatter for Backticks {
    fn format(&self, text: &str, _: Element) -> Vec<Span> {
        // Quotes do not span lines: that is a lone backtick, or a code block.
        text.split_inclusive('\n').flat_map(quoted_code).collect()
    }
}

/// The spans of one line, which is only changed if each backtick is a quote.
fn quoted_code(line: &str) -> Vec<Span> {
    // Between backticks, pieces alternate between text and code.
    let pieces: Vec<&str> = line.split('`').collect();
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let ambiguous = line.contains("``")
        // An odd number of backticks leaves an even number of pieces.
        || pieces.len().is_multiple_of(2)
        || pieces.windows(3).step_by(2).any(|around| {
            around[0].chars().next_back().is_some_and(is_word)
                || around[2].chars().next().is_some_and(is_word)
        });
    if ambiguous {
        return vec![Span::plain(line)];
    }
    pieces
        .iter()
        .enumerate()
        .map(|(index, piece)| match index % 2 {
            0 => Span::plain(*piece),
            _ => Span::role(Role::Code, *piece),
        })
        .collect()
}

/// What is needed to format text.
#[derive(Clone, Copy)]
pub(crate) struct Prose<'a> {
    pub(crate) theme: &'a Theme,
    pub(crate) formatter: Option<&'a dyn Formatter>,
    pub(crate) color: bool,
    pub(crate) tab_width: usize,
}

impl Prose<'_> {
    /// One line per line of text.
    pub(crate) fn lines(&self, text: impl Display, element: Element, style: &Style) -> Vec<Line> {
        let mut lines = vec![Line::new()];
        for span in self.spans(&text.to_string(), element) {
            let (text, style) = self.resolve(span, style);
            for (index, text) in text.split('\n').enumerate() {
                if index > 0 {
                    lines.push(Line::new());
                }
                if let Some(line) = lines.last_mut() {
                    line.push(text, &style);
                }
            }
        }
        lines
    }

    /// The same without styles.
    pub(crate) fn plain(&self, text: impl Display, element: Element) -> String {
        let plain = Prose {
            color: false,
            ..*self
        };
        let lines = plain.lines(text, element, &Style::new());
        lines.iter().map(Line::text).collect::<Vec<_>>().join("\n")
    }

    /// Text that is an identifier rather than prose, such as a code or a URL.
    pub(crate) fn inline(&self, text: impl Display) -> String {
        split(&text.to_string())
            .into_iter()
            .map(|part| match part {
                Part::Text(text) | Part::Marked(_, text) => sanitize_inline(&text),
            })
            .collect()
    }

    fn spans(&self, text: &str, element: Element) -> Vec<Span> {
        split(text)
            .into_iter()
            .flat_map(|part| match (part, self.formatter) {
                (Part::Marked(role, text), _) => vec![Span::role(role, text)],
                (Part::Text(text), None) => vec![Span::plain(text)],
                (Part::Text(text), Some(formatter)) => {
                    formatter.format(&sanitize(&text, self.tab_width), element)
                }
            })
            .collect()
    }

    fn resolve(&self, span: Span, inherited: &Style) -> (String, Style) {
        // Also for the result of a formatter, which must not write sequences.
        let text = sanitize(&span.text, self.tab_width);
        let role = match span.look {
            Look::Inherited => return (text, inherited.clone()),
            Look::Style(style) => return (text, style),
            Look::Role(role) => role,
        };
        match self.theme.role_style(role) {
            Some(style) if self.color => (text, style.clone()),
            // Without a style, only the quotes tell it apart.
            _ => (quoted(&text), inherited.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("run `a b` or `c`.", &["a b", "c"])]
    #[case("a lone ` stays", &[])]
    #[case("nothing `` here", &[])]
    #[case("not `across\nlines` or", &[])]
    #[case("it`s `quoted`", &[])]
    #[case("cannot read `a`b`c.txt`", &[])]
    #[case("write ``x`` here", &[])]
    #[case("cannot open `a ` b`", &[])]
    #[case("two `Foo`s", &[])]
    #[case("run `a`, then `b`: (`c`)", &["a", "b", "c"])]
    #[case("keep `a`\nand `b`c", &["a"])]
    fn backticks_delimit_code(#[case] text: &str, #[case] expected: &[&str]) {
        let spans = Backticks.format(text, Element::Message);
        let code: Vec<_> = spans
            .iter()
            .filter(|span| span.look == Look::Role(Role::Code))
            .map(|span| span.text.as_str())
            .collect();
        assert_eq!(code, expected);

        let theme = Theme::default();
        let prose = Prose {
            theme: &theme,
            formatter: Some(&Backticks),
            color: false,
            tab_width: 4,
        };
        assert_eq!(prose.plain(text, Element::Message), text);
    }
}
