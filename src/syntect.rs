//! Syntax highlighting with `syntect`.

use std::ops::Range;
use std::path::Path;
use std::sync::LazyLock;

use console::Style;
use console_colors::{ColorLevel, Stream, detect_stream};
use miette::SpanContents;
use syntect::highlighting::{
    Color, HighlightIterator, HighlightState, Highlighter as ThemeHighlighter, Theme, ThemeSet,
};
use syntect::parsing::{ParseState, ScopeStack, SyntaxReference, SyntaxSet};

use crate::{Highlighter, LineHighlighter};

/// The syntaxes and the theme used by default.
static DEFAULTS: LazyLock<Assets> = LazyLock::new(|| Assets {
    // Lines are highlighted without their line ending.
    syntaxes: SyntaxSet::load_defaults_nonewlines(),
    theme: ThemeSet::load_defaults()
        .themes
        .remove("base16-ocean.dark")
        .unwrap_or_default(),
});

#[derive(Debug)]
struct Assets {
    syntaxes: SyntaxSet,
    theme: Theme,
}

/// A [`Highlighter`] that uses [`syntect`]. It needs the `syntect` feature.
///
/// The syntax comes from the language of the source code. Without a language, it
/// comes from the extension of its name, and without an extension, from its first
/// line if the snippet includes it. An unknown language or extension does not fall
/// back to the next one.
///
/// Unknown syntaxes have no style: the default ones include neither TOML nor
/// TypeScript, which [`SyntectHighlighter::new`] can add.
///
/// ```
/// use miette_console::{ConsoleHandler, SyntectHighlighter};
///
/// let handler = ConsoleHandler::builder()
///     .highlighter(SyntectHighlighter::default())
///     .build();
/// ```
#[derive(Debug, Default)]
pub struct SyntectHighlighter {
    /// Loaded on first use if absent: most runs have no error to show.
    assets: Option<Assets>,
}

impl SyntectHighlighter {
    /// Use other syntaxes and another theme.
    ///
    /// Load the syntaxes for lines without line endings, for instance with
    /// [`SyntaxSet::load_defaults_nonewlines`].
    #[must_use]
    pub fn new(syntaxes: SyntaxSet, theme: Theme) -> Self {
        Self {
            assets: Some(Assets { syntaxes, theme }),
        }
    }
}

impl Assets {
    fn syntax(&self, contents: &dyn SpanContents<'_>) -> Option<&SyntaxReference> {
        if let Some(language) = contents.language() {
            return self.syntaxes.find_syntax_by_token(language);
        }
        let extension = contents
            .name()
            .and_then(|name| Path::new(name).extension()?.to_str());
        if let Some(extension) = extension {
            return self.syntaxes.find_syntax_by_extension(extension);
        }
        // Only the beginning of the file says something about its syntax.
        if contents.line() > 0 {
            return None;
        }
        let first = contents.data().split(|byte| *byte == b'\n').next()?;
        self.syntaxes
            .find_syntax_by_first_line(std::str::from_utf8(first).ok()?)
    }
}

impl Highlighter for SyntectHighlighter {
    fn start<'a>(&'a self, contents: &dyn SpanContents<'_>) -> Box<dyn LineHighlighter + 'a> {
        let assets = self.assets.as_ref().unwrap_or_else(|| &DEFAULTS);
        let Some(syntax) = assets.syntax(contents) else {
            return Box::new(Unknown);
        };
        let theme = ThemeHighlighter::new(&assets.theme);
        Box::new(Lines {
            syntaxes: &assets.syntaxes,
            parser: ParseState::new(syntax),
            state: HighlightState::new(&theme, ScopeStack::new()),
            theme,
            true_colors: detect_stream(Stream::Stderr).level() == ColorLevel::TrueColor,
        })
    }
}

struct Unknown;

impl LineHighlighter for Unknown {
    fn highlight(&mut self, _: &str) -> Vec<(Range<usize>, Style)> {
        Vec::new()
    }
}

struct Lines<'a> {
    syntaxes: &'a SyntaxSet,
    parser: ParseState,
    state: HighlightState,
    theme: ThemeHighlighter<'a>,
    true_colors: bool,
}

impl LineHighlighter for Lines<'_> {
    fn highlight(&mut self, line: &str) -> Vec<(Range<usize>, Style)> {
        // A broken syntax definition is no reason to hide the source code.
        let Ok(operations) = self.parser.parse_line(line, self.syntaxes) else {
            return Vec::new();
        };
        let mut start = 0;
        HighlightIterator::new(&mut self.state, &operations, line, &self.theme)
            .map(|(style, text)| {
                let range = start..start + text.len();
                start = range.end;
                (range, foreground(style.foreground, self.true_colors))
            })
            .collect()
    }
}

/// Themes have 24-bit colors, which not all terminals can show.
fn foreground(Color { r, g, b, .. }: Color, true_colors: bool) -> Style {
    if true_colors {
        return Style::new().true_color(r, g, b);
    }
    // The 6×6×6 cube of the 256-color palette, whose levels are 0, 95, 135...
    let level = |value: u8| match value {
        0..=47 => 0,
        48..=114 => 1,
        _ => (value - 35) / 40,
    };
    Style::new().color256(16 + 36 * level(r) + 6 * level(g) + level(b))
}

#[cfg(test)]
mod tests {
    use miette::{NamedSource, SourceCode};
    use rstest::rstest;

    use super::*;

    fn styles(source: &NamedSource<&'static str>, line: &str) -> usize {
        let contents = source.read_span(&(0, 1).into(), 1, 1).unwrap();
        let highlighter = SyntectHighlighter::default();
        let ranges = highlighter.start(&*contents).highlight(line);
        // Every byte is covered once, in order.
        let mut end = 0;
        for (range, _) in &ranges {
            assert_eq!(range.start, end);
            end = range.end;
        }
        ranges.len()
    }

    #[rstest]
    #[case::extension(NamedSource::new("main.rs", "fn main() {}"), true)]
    #[case::language(NamedSource::new("main", "fn main() {}").with_language("Rust"), true)]
    #[case::first_line(NamedSource::new("script", "#!/bin/bash"), true)]
    #[case::unknown(NamedSource::new("main.unknown", "fn main() {}"), false)]
    fn the_syntax_is_detected(#[case] source: NamedSource<&'static str>, #[case] known: bool) {
        assert_eq!(styles(&source, "echo 'é' # comment") > 0, known);
    }

    #[rstest]
    #[case((0, 0, 0), 16)]
    #[case((255, 255, 255), 231)]
    #[case((95, 135, 175), 67)]
    fn colors_fall_back_to_the_closest_of_the_palette(
        #[case] (r, g, b): (u8, u8, u8),
        #[case] expected: u8,
    ) {
        let color = Color { r, g, b, a: 255 };
        assert_eq!(foreground(color, false), Style::new().color256(expected));
    }
}
