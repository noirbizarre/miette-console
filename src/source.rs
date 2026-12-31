//! Reading the source code around labels, for both kinds of report.
//!
//! The rules for merging snippets and for placing spans on lines are adapted from
//! `miette`'s handlers (Apache-2.0) and modified, see `NOTICE`.

use miette::{LabeledSpan, MietteError, SourceCode, SourceSpan, SpanContents};
use textwrap::core::display_width;

/// A character of the source and the byte it starts at.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cell {
    pub(crate) char: char,
    offset: usize,
}

#[derive(Debug)]
pub(crate) struct SourceLine {
    /// Counted from one.
    pub(crate) number: usize,
    offset: usize,
    /// In bytes, line ending included.
    length: usize,
    /// In bytes, line ending excluded.
    text_length: usize,
    /// Without the line ending.
    pub(crate) cells: Vec<Cell>,
}

/// Columns a character takes, tabs aside.
pub(crate) fn char_width(c: char) -> usize {
    // Control characters are shown as a one-column replacement.
    if c.is_control() {
        1
    } else {
        display_width(c.encode_utf8(&mut [0; 4]))
    }
}

impl SourceLine {
    pub(crate) fn text(&self) -> String {
        self.cells.iter().map(|cell| cell.char).collect()
    }

    /// Characters with the columns they take, given where tabs stop.
    pub(crate) fn widths(&self, tab_width: usize) -> impl Iterator<Item = (Cell, usize)> + '_ {
        let mut column = 0;
        self.cells.iter().map(move |cell| {
            let width = match cell.char {
                '\t' if tab_width > 0 => tab_width - column % tab_width,
                '\t' => 0,
                c => char_width(c),
            };
            column += width;
            (*cell, width)
        })
    }

    /// The column where the character holding byte `offset` starts.
    pub(crate) fn column_start(&self, offset: usize, tab_width: usize) -> usize {
        let holding = self
            .cells
            .iter()
            .rposition(|cell| cell.offset <= offset)
            // Past the text: the line ending is shown after the last character.
            .filter(|_| offset < self.text_end())
            .unwrap_or(self.cells.len());
        let width: usize = self.widths(tab_width).take(holding).map(|(_, w)| w).sum();
        width + usize::from(offset > self.text_end())
    }

    /// The column after the last character that starts before byte `offset`.
    pub(crate) fn column_end(&self, offset: usize, tab_width: usize) -> usize {
        let width: usize = self
            .widths(tab_width)
            .take_while(|(cell, _)| cell.offset < offset)
            .map(|(_, width)| width)
            .sum();
        width + usize::from(offset > self.text_end())
    }

    /// The byte after the text, where the line ending starts.
    fn text_end(&self) -> usize {
        self.offset + self.text_length
    }

    fn end(&self) -> usize {
        self.offset + self.length
    }

    /// Whether the span starts and ends on this line.
    pub(crate) fn contains(&self, span: &SourceSpan) -> bool {
        span.offset() >= self.offset && span.offset() + span.len() <= self.end()
    }

    /// Whether the span covers any of this line.
    pub(crate) fn touches(&self, span: &SourceSpan) -> bool {
        // An empty span still points at something.
        let end = span.offset() + span.len().max(1);
        span.offset() < self.end() && end > self.offset
    }

    /// Whether the span covers this line and others.
    pub(crate) fn crossed_by(&self, span: &SourceSpan) -> bool {
        let end = span.offset() + span.len().max(1);
        self.touches(span) && !(span.offset() >= self.offset && end <= self.end())
    }

    pub(crate) fn starts(&self, span: &SourceSpan) -> bool {
        span.offset() >= self.offset
    }

    pub(crate) fn ends(&self, span: &SourceSpan) -> bool {
        let end = span.offset() + span.len();
        end >= self.offset && end <= self.end()
    }

    /// Where the span is on this line, for a report without drawings.
    pub(crate) fn place(&self, span: &SourceSpan, is_last: bool) -> Option<Place> {
        // Labels of later snippets are not on this line, even if it is the last one.
        if span.offset() > self.text_end() && span.offset() >= self.end() {
            return None;
        }
        let end = span.offset() + span.len();
        let starts = span.offset() >= self.offset;
        let ends = is_last || end <= self.text_end();
        // Columns count from one, and the last one belongs to the span.
        let first = || self.column_start(span.offset(), 1) + 1;
        let last = || self.column_end(end, 1);
        if starts && ends {
            let first = first();
            Some(Place::Within {
                first,
                last: if span.is_empty() { first } else { last() },
            })
        } else if starts && span.offset() <= self.text_end() {
            Some(Place::Starts { first: first() })
        } else if !starts && ends && end >= self.offset {
            Some(Place::Ends { last: last() })
        } else {
            None
        }
    }
}

/// Columns of a span on one line.
#[derive(Debug, PartialEq)]
pub(crate) enum Place {
    Within { first: usize, last: usize },
    Starts { first: usize },
    Ends { last: usize },
}

/// Consecutive lines of source, and the span they were read around.
pub(crate) struct Snippet<'a> {
    pub(crate) contents: Box<dyn SpanContents<'a> + 'a>,
    pub(crate) lines: Vec<SourceLine>,
    span: SourceSpan,
}

impl Snippet<'_> {
    /// The label that gives the snippet its position: the primary one if any.
    pub(crate) fn main_label<'l>(&self, labels: &'l [LabeledSpan]) -> Option<&'l LabeledSpan> {
        let end = self.span.offset() + self.span.len();
        let inside = || {
            labels.iter().filter(|label| {
                label.offset() >= self.span.offset() && label.offset() + label.len() <= end
            })
        };
        inside()
            .find(|label| label.primary())
            .or_else(|| inside().next())
    }
}

/// A label whose span could not be read from the source.
#[derive(Debug)]
pub(crate) struct Unreadable {
    pub(crate) label: LabeledSpan,
    pub(crate) error: MietteError,
}

/// Read the source around `labels`, which must be sorted by offset.
///
/// Labels whose surroundings overlap share a snippet.
pub(crate) fn snippets<'a>(
    source: &'a dyn SourceCode,
    labels: &[LabeledSpan],
    context_lines: usize,
) -> Result<Vec<Snippet<'a>>, Unreadable> {
    let mut snippets: Vec<Snippet<'a>> = Vec::new();
    for label in labels {
        let read = |span: SourceSpan| {
            let contents = source.read_span(&span, context_lines, context_lines)?;
            Ok(Snippet {
                lines: split_lines(&*contents),
                contents,
                span,
            })
        };
        let snippet = read(*label.inner()).map_err(|error| Unreadable {
            label: label.clone(),
            error,
        })?;
        if let Some(previous) = snippets.last_mut() {
            let next_line = previous.contents.line() + previous.contents.line_count();
            if next_line >= snippet.contents.line() {
                let start = previous.span.offset();
                let end = (start + previous.span.len()).max(label.offset() + label.len());
                // A source may refuse the larger span; two snippets still work.
                if let Ok(merged) = read((start, end - start).into()) as Result<_, MietteError> {
                    *previous = merged;
                    continue;
                }
            }
        }
        snippets.push(snippet);
    }
    Ok(snippets)
}

/// Decode and split, keeping the byte offsets that labels refer to.
fn split_lines(contents: &dyn SpanContents<'_>) -> Vec<SourceLine> {
    let mut offset = contents.span().offset();
    let mut lines = Vec::new();
    let data = contents.data().split_inclusive(|byte| *byte == b'\n');
    for (number, bytes) in (contents.line() + 1..).zip(data) {
        let text = bytes
            .strip_suffix(b"\n")
            .map_or(bytes, |text| text.strip_suffix(b"\r").unwrap_or(text));
        let mut cells = Vec::with_capacity(text.len());
        let mut position = offset;
        for chunk in text.utf8_chunks() {
            for char in chunk.valid().chars() {
                cells.push(Cell {
                    char,
                    offset: position,
                });
                position += char.len_utf8();
            }
            if !chunk.invalid().is_empty() {
                // One replacement for the sequence, which may be shorter than the
                // replacement itself: offsets have to follow the original bytes.
                cells.push(Cell {
                    char: char::REPLACEMENT_CHARACTER,
                    offset: position,
                });
                position += chunk.invalid().len();
            }
        }
        lines.push(SourceLine {
            number,
            offset,
            length: bytes.len(),
            text_length: text.len(),
            cells,
        });
        offset += bytes.len();
    }
    lines
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    fn lines(source: &'static [u8]) -> Vec<SourceLine> {
        let contents = source
            .read_span(&(0, source.len()).into(), 0, 0)
            .expect("the whole source is readable");
        split_lines(&*contents)
    }

    #[test]
    fn offsets_follow_the_bytes_of_an_invalid_sequence() {
        let line = &lines(b"a\xffb = 1\n")[0];
        assert_eq!(line.text(), "a\u{fffd}b = 1");
        assert_eq!(line.column_start(2, 4), 2);
        assert_eq!(line.column_end(3, 4), 3);
    }

    #[test]
    fn a_span_inside_a_character_covers_all_of_it() {
        let line = &lines("a漢b".as_bytes())[0];
        assert_eq!(line.column_start(2, 4), 1);
        assert_eq!(line.column_end(3, 4), 3);
    }

    #[test]
    fn tabs_reach_the_next_stop() {
        let line = &lines(b"a\tb")[0];
        assert_eq!(line.column_start(2, 4), 4);
    }
}
