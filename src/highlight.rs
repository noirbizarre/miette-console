//! Syntax highlighting of source code.

use std::ops::Range;

use console::Style;
use miette::SpanContents;

/// Gives styles to source code.
///
/// It is only used in reports with colors.
///
/// ```
/// use std::ops::Range;
///
/// use console::Style;
/// use miette::SpanContents;
/// use miette_console::{Highlighter, LineHighlighter};
///
/// /// Dims comments.
/// struct Comments;
///
/// impl Highlighter for Comments {
///     fn start<'a>(&'a self, _: &dyn SpanContents<'_>) -> Box<dyn LineHighlighter + 'a> {
///         Box::new(Comments)
///     }
/// }
///
/// impl LineHighlighter for Comments {
///     fn highlight(&mut self, line: &str) -> Vec<(Range<usize>, Style)> {
///         let comment = line.find('#').map(|start| (start..line.len(), Style::new().dim()));
///         comment.into_iter().collect()
///     }
/// }
/// ```
pub trait Highlighter: Send + Sync {
    /// Start a snippet. Its name and language tell which syntax it has.
    fn start<'a>(&'a self, contents: &dyn SpanContents<'_>) -> Box<dyn LineHighlighter + 'a>;
}

/// Highlights the lines of one snippet, from first to last.
pub trait LineHighlighter {
    /// The styles of a line, by byte range. Text outside of the ranges has no
    /// style, and the last range wins where they overlap.
    fn highlight(&mut self, line: &str) -> Vec<(Range<usize>, Style)>;
}
