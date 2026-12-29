//! Styled text that is laid out before it is written.
//!
//! Layout works on spans: visible text next to its style. Escape sequences only
//! appear in [`write_lines`], so they can never be measured, wrapped or split.

use std::rc::Rc;

use console::Style;
use textwrap::core::{Word, break_words, display_width};
use textwrap::word_splitters::split_words;
use textwrap::{WordSeparator, WordSplitter, WrapAlgorithm};

/// Text with one style, and possibly a link target.
#[derive(Clone, Debug, PartialEq)]
struct Span {
    text: String,
    style: Style,
    link: Option<Rc<str>>,
}

/// One line of output, without its line ending.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Line(Vec<Span>);

impl Line {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn styled(text: impl Into<String>, style: &Style) -> Self {
        Self::new().with(text, style)
    }

    pub(crate) fn plain(text: impl Into<String>) -> Self {
        Self::styled(text, &Style::new())
    }

    pub(crate) fn with(mut self, text: impl Into<String>, style: &Style) -> Self {
        self.push(text, style);
        self
    }

    pub(crate) fn push(&mut self, text: impl Into<String>, style: &Style) {
        self.push_span(Span {
            text: text.into(),
            style: style.clone(),
            link: None,
        });
    }

    fn push_span(&mut self, span: Span) {
        match self.0.last_mut() {
            _ if span.text.is_empty() => {}
            // One run per style, so that output has no redundant sequences.
            Some(last) if last.style == span.style && last.link == span.link => {
                last.text += &span.text;
            }
            _ => self.0.push(span),
        }
    }

    pub(crate) fn append(&mut self, other: Line) {
        for span in other.0 {
            self.push_span(span);
        }
    }

    /// Make everything on this line point at `url`.
    pub(crate) fn linked(mut self, url: &str) -> Self {
        let url: Rc<str> = url.into();
        for span in &mut self.0 {
            span.link = Some(url.clone());
        }
        self
    }

    pub(crate) fn text(&self) -> String {
        self.0.iter().map(|span| span.text.as_str()).collect()
    }

    pub(crate) fn width(&self) -> usize {
        self.0.iter().map(|span| display_width(&span.text)).sum()
    }

    /// The part of the line between two byte offsets of [`Line::text`].
    fn slice(&self, start: usize, end: usize) -> Line {
        let mut offset = 0;
        let mut spans = Vec::new();
        for span in &self.0 {
            let from = start.saturating_sub(offset).min(span.text.len());
            let to = end.saturating_sub(offset).min(span.text.len());
            if from < to {
                spans.push(Span {
                    text: span.text[from..to].to_owned(),
                    ..span.clone()
                });
            }
            offset += span.text.len();
        }
        Line(spans)
    }

    fn trimmed(&self) -> Line {
        self.slice(0, self.text().trim_end_matches(' ').len())
    }
}

/// How prose is fitted to the terminal.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wrap {
    /// Columns available, indentation included.
    pub(crate) width: usize,
    pub(crate) wrap_lines: bool,
    pub(crate) break_words: bool,
}

/// Wrap `lines`, starting the first output line with `first` and others with `rest`.
pub(crate) fn wrap(lines: &[Line], first: &Line, rest: &Line, options: Wrap) -> Vec<Line> {
    // At least one column: a terminal narrower than the indentation still has to
    // show the text.
    let width = options
        .width
        .saturating_sub(first.width().max(rest.width()))
        .max(1);
    let mut wrapped = Vec::new();
    for line in lines {
        if options.wrap_lines {
            wrap_line(line, width, options.break_words, &mut wrapped);
        } else {
            wrapped.push(line.clone());
        }
    }
    indent(wrapped, first, rest)
}

/// Prefix the first line with `first` and every other one with `rest`.
pub(crate) fn indent(lines: Vec<Line>, first: &Line, rest: &Line) -> Vec<Line> {
    lines
        .into_iter()
        .enumerate()
        .map(|(index, line)| {
            let mut indented = if index == 0 { first } else { rest }.clone();
            indented.append(line);
            indented
        })
        .collect()
}

fn wrap_line(line: &Line, width: usize, break_long: bool, output: &mut Vec<Line>) {
    let text = line.text();
    // Explicit choices, here and below: what `new()` returns depends on the
    // features that other crates of the build enable.
    let words = split_words(
        WordSeparator::AsciiSpace.find_words(&text),
        &WordSplitter::HyphenSplitter,
    );
    let words: Vec<Word<'_>> = if break_long {
        break_words(words, width)
    } else {
        words.collect()
    };
    let mut offset = 0;
    for words in WrapAlgorithm::FirstFit.wrap(&words, &[width]) {
        // Words are contiguous in `text`, so their lengths locate the slice.
        let length: usize = words
            .iter()
            .map(|word| word.len() + word.whitespace.len())
            .sum();
        let trailing = words.last().map_or(0, |word| word.whitespace.len());
        output.push(line.slice(offset, offset + length - trailing));
        offset += length;
    }
}

/// Remove everything a terminal would interpret from text of unknown origin.
///
/// Newlines are kept: they are layout, and the caller splits on them.
pub(crate) fn sanitize(text: &str, tab_width: usize) -> String {
    let mut clean = String::with_capacity(text.len());
    for c in console::strip_ansi_codes(text).chars() {
        match c {
            '\n' => clean.push('\n'),
            '\t' => clean.extend(std::iter::repeat_n(' ', tab_width)),
            // Includes a lone ESC and the C1 range, which some terminals obey.
            c if c.is_control() => {}
            c => clean.push(c),
        }
    }
    clean
}

/// [`sanitize`] for text that has to stay on its line, such as a file name.
pub(crate) fn sanitize_inline(text: &str) -> String {
    sanitize(text, 1).replace('\n', " ")
}

/// Write each line followed by a newline, with escape sequences only if `color`.
///
/// Links are part of the lines: layout adds them only when they are wanted.
pub(crate) fn write_lines(
    f: &mut impl std::fmt::Write,
    lines: &[Line],
    color: bool,
) -> std::fmt::Result {
    for line in lines {
        let line = line.trimmed();
        let mut link: Option<&Rc<str>> = None;
        for span in &line.0 {
            if span.link.as_ref() != link {
                if link.is_some() {
                    f.write_str("\x1b]8;;\x1b\\")?;
                }
                if let Some(url) = &span.link {
                    write!(f, "\x1b]8;;{url}\x1b\\")?;
                }
                link = span.link.as_ref();
            }
            // Forced both ways: the decision is already made, and console's
            // global switch must not contradict it.
            let style = span.style.clone().force_styling(color);
            write!(f, "{}", style.apply_to(&span.text))?;
        }
        if link.is_some() {
            f.write_str("\x1b]8;;\x1b\\")?;
        }
        f.write_char('\n')?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    const OPTIONS: Wrap = Wrap {
        width: 12,
        wrap_lines: true,
        break_words: true,
    };

    fn texts(lines: &[Line]) -> Vec<String> {
        lines.iter().map(Line::text).collect()
    }

    #[test]
    fn styles_do_not_count_towards_the_width() {
        let red = Style::new().red();
        let styled = Line::styled("one ", &red)
            .with("two", &Style::new().bold())
            .with(" three", &red);
        let plain = Line::plain("one two three");
        let none = Line::new();
        assert_eq!(
            texts(&wrap(&[styled], &none, &none, OPTIONS)),
            texts(&wrap(&[plain], &none, &none, OPTIONS)),
        );
    }

    #[test]
    fn a_style_continues_on_the_next_line() {
        let bold = Style::new().bold();
        let line = Line::styled("first two three four", &bold);
        let wrapped = wrap(&[line], &Line::new(), &Line::new(), OPTIONS);
        assert_eq!(
            wrapped,
            [
                Line::styled("first two", &bold),
                Line::styled("three four", &bold)
            ]
        );
        let mut output = String::new();
        write_lines(&mut output, &wrapped, true).unwrap();
        assert_eq!(
            output,
            "\x1b[1mfirst two\x1b[0m\n\x1b[1mthree four\x1b[0m\n"
        );
    }

    #[test]
    fn neighbors_with_the_same_style_share_their_sequences() {
        let red = Style::new().red();
        let mut line = Line::styled("a", &red);
        line.append(Line::styled("b", &red));
        assert_eq!(line, Line::styled("ab", &red));
    }

    #[test]
    fn wide_characters_take_two_columns() {
        let wrapped = wrap(
            &[Line::plain("漢字漢字漢字漢字")],
            &Line::new(),
            &Line::new(),
            OPTIONS,
        );
        assert_eq!(texts(&wrapped), ["漢字漢字漢字", "漢字"]);
    }

    #[test]
    fn a_terminal_narrower_than_the_indentation_still_shows_the_text() {
        let indent = Line::plain("        ");
        let options = Wrap {
            width: 0,
            ..OPTIONS
        };
        let wrapped = wrap(&[Line::plain("ab")], &indent, &indent, options);
        assert_eq!(texts(&wrapped), ["        a", "        b"]);
    }

    #[test]
    fn terminal_sequences_are_removed_from_untrusted_text() {
        assert_eq!(
            sanitize("a\x1b[31mb\x1b]8;;http://x\x1b\\c\x07\r\n\td\u{9b}m\x1b", 2),
            "abc\n  d"
        );
    }

    #[test]
    fn a_link_is_closed_before_the_end_of_the_line() {
        let mut output = String::new();
        let line = Line::plain("docs").linked("https://example.com");
        write_lines(&mut output, &[line], false).unwrap();
        assert_eq!(
            output,
            "\x1b]8;;https://example.com\x1b\\docs\x1b]8;;\x1b\\\n"
        );
    }
}
