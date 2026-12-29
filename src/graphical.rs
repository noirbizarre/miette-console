//! The report with drawings, laid out like `miette`'s `fancy`.
//!
//! Adapted from `miette`'s `GraphicalReportHandler` (Apache-2.0) and modified, see
//! `NOTICE`.

use std::error::Error;
use std::fmt::Display;

use console::Style;
use miette::{Diagnostic, LabeledSpan, Severity, SourceCode, SourceSpan, SpanContents};

use crate::source::{self, Snippet, SourceLine};
use crate::text::{Line, Wrap, indent, sanitize, sanitize_inline, wrap};
use crate::theme::{Characters, Theme};

/// Settings that no longer depend on the environment.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Graphical<'a> {
    pub(crate) theme: &'a Theme,
    pub(crate) characters: &'a Characters,
    pub(crate) wrap: Wrap,
    pub(crate) links: bool,
    pub(crate) context_lines: usize,
    pub(crate) tab_width: usize,
    pub(crate) causes: bool,
    pub(crate) nest_related: bool,
}

type Source<'a> = Option<&'a dyn SourceCode>;

/// An error found by following causes.
#[derive(Clone, Copy)]
pub(crate) enum Cause<'a> {
    Diagnostic(&'a dyn Diagnostic),
    Error(&'a (dyn Error + 'static)),
}

/// The errors that led to `diagnostic`, closest first.
pub(crate) fn causes(diagnostic: &dyn Diagnostic) -> Vec<Cause<'_>> {
    fn cause(diagnostic: &dyn Diagnostic) -> Option<Cause<'_>> {
        diagnostic
            .diagnostic_source()
            .map(Cause::Diagnostic)
            .or_else(|| diagnostic.source().map(Cause::Error))
    }
    std::iter::successors(cause(diagnostic), |previous| match *previous {
        Cause::Diagnostic(diagnostic) => cause(diagnostic),
        Cause::Error(error) => error.source().map(Cause::Error),
    })
    .collect()
}

pub(crate) fn severity(diagnostic: &dyn Diagnostic) -> Severity {
    diagnostic.severity().unwrap_or(Severity::Error)
}

impl Graphical<'_> {
    pub(crate) fn report(&self, diagnostic: &dyn Diagnostic, footer: Option<&str>) -> Vec<Line> {
        let mut lines = self.header(diagnostic);
        if !lines.is_empty() {
            lines.push(Line::new());
        }
        lines.extend(self.body(diagnostic, None, self.causes));
        if let Some(footer) = footer {
            let margin = Line::plain("  ");
            lines.push(Line::new());
            lines.extend(self.fit(&self.prose(footer, &Style::new()), &margin, &margin));
        }
        lines
    }

    /// Everything but the code.
    fn body(&self, diagnostic: &dyn Diagnostic, parent: Source<'_>, causes: bool) -> Vec<Line> {
        let source = diagnostic.source_code().or(parent);
        let mut lines = self.message(diagnostic);
        if causes {
            lines.extend(self.causes(diagnostic, source));
        }
        lines.extend(self.snippets(diagnostic, source));
        lines.extend(self.help(diagnostic));
        lines.extend(self.related(diagnostic, source));
        lines
    }

    /// Text from the diagnostic, one line per line of text.
    fn prose(&self, text: impl Display, style: &Style) -> Vec<Line> {
        sanitize(&text.to_string(), self.tab_width)
            .split('\n')
            .map(|line| Line::styled(line, style))
            .collect()
    }

    /// Wrap to the terminal, minus the margin that `fancy` keeps on the right.
    fn fit(&self, lines: &[Line], first: &Line, rest: &Line) -> Vec<Line> {
        let width = self.wrap.width.saturating_sub(2);
        wrap(lines, first, rest, Wrap { width, ..self.wrap })
    }

    /// The code and the URL. Empty without either.
    fn header(&self, diagnostic: &dyn Diagnostic) -> Vec<Line> {
        let style = self.theme.severity(severity(diagnostic));
        let link = &self.theme.link;
        let mut line = Line::new();
        if let Some(code) = diagnostic.code() {
            line.push(sanitize_inline(&code.to_string()), style);
        }
        if let Some(url) = diagnostic.url() {
            let url = sanitize_inline(&url.to_string());
            if !line.text().is_empty() {
                line.push(" ", &Style::new());
            }
            line = if self.links {
                line.with("(link)", link).linked(&url)
            } else {
                line.with("(", &Style::new())
                    .with(url, link)
                    .with(")", &Style::new())
            };
        }
        if line.text().is_empty() {
            Vec::new()
        } else {
            vec![line]
        }
    }

    fn message(&self, diagnostic: &dyn Diagnostic) -> Vec<Line> {
        let severity = severity(diagnostic);
        let style = self.theme.severity(severity);
        let bullet = |c: char| Line::plain("  ").with(c, style).with(" ", &Style::new());
        self.fit(
            &self.prose(diagnostic, &Style::new()),
            &bullet(self.characters.severity(severity)),
            &bullet(self.characters.vertical),
        )
    }

    /// What precedes an error drawn as a branch: its first line, then the others.
    fn branch(&self, style: &Style, is_last: bool) -> (Line, Line) {
        let c = self.characters;
        let corner = if is_last {
            c.bottom_left
        } else {
            c.branch_right
        };
        let bar = if is_last { ' ' } else { c.vertical };
        (
            Line::styled(
                format!("  {corner}{}{} ", c.horizontal, c.arrow_right),
                style,
            ),
            Line::styled(format!("  {bar}   "), style),
        )
    }

    /// A whole diagnostic, drawn as a branch of another one.
    fn nested(
        &self,
        diagnostic: &dyn Diagnostic,
        source: Source<'_>,
        causes: bool,
        (first, rest): &(Line, Line),
    ) -> Vec<Line> {
        let mut inner = *self;
        inner.wrap.width = inner.wrap.width.saturating_sub(rest.width());
        let mut lines = inner.header(diagnostic);
        if !lines.is_empty() {
            lines.push(Line::new());
        }
        lines.extend(inner.body(diagnostic, source, causes));
        // Already wrapped to the narrower width. Wrapping again could only break
        // source code, and separate it from its labels.
        indent(lines, first, rest)
    }

    fn causes(&self, diagnostic: &dyn Diagnostic, source: Source<'_>) -> Vec<Line> {
        let style = self.theme.severity(severity(diagnostic));
        let causes = causes(diagnostic);
        let mut lines = Vec::new();
        for (index, cause) in causes.iter().enumerate() {
            let branch = self.branch(style, index + 1 == causes.len());
            match cause {
                Cause::Diagnostic(cause) => {
                    // Its own causes are the next ones in this list.
                    lines.extend(self.nested(*cause, source, false, &branch));
                    lines.push(branch.1);
                }
                Cause::Error(error) => {
                    let text = self.prose(error, &Style::new());
                    lines.extend(self.fit(&text, &branch.0, &branch.1));
                }
            }
        }
        lines
    }

    fn help(&self, diagnostic: &dyn Diagnostic) -> Vec<Line> {
        let Some(help) = diagnostic.help() else {
            return Vec::new();
        };
        self.fit(
            &self.prose(help, &Style::new()),
            &Line::styled("  help: ", &self.theme.help),
            &Line::plain("        "),
        )
    }

    fn related(&self, diagnostic: &dyn Diagnostic, source: Source<'_>) -> Vec<Line> {
        let style = self.theme.severity(severity(diagnostic));
        let related: Vec<_> = diagnostic.related().into_iter().flatten().collect();
        let mut lines = Vec::new();
        for (index, diagnostic) in related.iter().enumerate() {
            if self.nest_related {
                let branch = self.branch(style, index + 1 == related.len());
                lines.extend(self.nested(*diagnostic, source, self.causes, &branch));
                continue;
            }
            let mut title = Line::plain(match severity(*diagnostic) {
                Severity::Error => "Error: ",
                Severity::Warning => "Warning: ",
                Severity::Advice => "Advice: ",
            });
            lines.push(Line::new());
            let header = self.header(*diagnostic);
            let has_header = !header.is_empty();
            header.into_iter().for_each(|line| title.append(line));
            lines.push(title);
            if has_header {
                lines.push(Line::new());
            }
            lines.extend(self.body(*diagnostic, source, self.causes));
        }
        lines
    }

    fn snippets(&self, diagnostic: &dyn Diagnostic, source: Source<'_>) -> Vec<Line> {
        let (Some(source), Some(labels)) = (source, diagnostic.labels()) else {
            return Vec::new();
        };
        let mut labels: Vec<_> = labels.collect();
        labels.sort_by_key(LabeledSpan::offset);
        match source::snippets(source, &labels, self.context_lines) {
            Ok(snippets) => snippets
                .iter()
                .flat_map(|snippet| self.snippet(source, snippet, &labels))
                .collect(),
            Err(failure) => {
                let link = &self.theme.link;
                let none = Style::new();
                let name = sanitize_inline(failure.label.label().unwrap_or("<none>"));
                vec![
                    Line::plain("  [")
                        .with("Failed to read contents for label", &self.theme.error)
                        .with(" `", &none)
                        .with(name, link)
                        .with("` (offset: ", &none)
                        .with(failure.label.offset().to_string(), link)
                        .with(", length: ", &none)
                        .with(failure.label.len().to_string(), link)
                        .with("): ", &none)
                        .with(
                            sanitize_inline(&format!("{:?}", failure.error)),
                            &self.theme.warning,
                        )
                        .with("]", &none),
                ]
            }
        }
    }

    fn snippet(
        &self,
        source: &dyn SourceCode,
        snippet: &Snippet<'_>,
        spans: &[LabeledSpan],
    ) -> Vec<Line> {
        let labels: Vec<Label> = spans
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let style = self.theme.highlight(index);
                Label {
                    text: label.label().map(|text| self.prose(text, &style)),
                    span: *label.inner(),
                    style,
                }
            })
            .collect();
        let number_width = snippet
            .lines
            .last()
            .map_or(1, |line| line.number.to_string().len());
        let depth = snippet
            .lines
            .iter()
            .map(|line| labels.iter().filter(|l| line.crossed_by(&l.span)).count())
            .max()
            .unwrap_or(0);
        let drawing = Drawing {
            graphical: self,
            labels: &labels,
            number_width,
            depth,
        };

        let mut lines = vec![self.snippet_title(source, snippet, spans, number_width)];
        for line in &snippet.lines {
            lines.push(drawing.source(line));
            lines.extend(drawing.annotations(line));
        }
        let c = self.characters;
        lines.push(Line::plain(format!(
            "{:number_width$}  {}{}",
            "",
            c.bottom_left,
            String::from(c.horizontal).repeat(4)
        )));
        lines
    }

    /// The line above the source: its name and the position of the main label.
    fn snippet_title(
        &self,
        source: &dyn SourceCode,
        snippet: &Snippet<'_>,
        labels: &[LabeledSpan],
        number_width: usize,
    ) -> Line {
        let c = self.characters;
        let none = Style::new();
        let mut title = Line::plain(format!(
            "{:number_width$}  {}{}",
            "", c.top_left, c.horizontal
        ));
        // Without context, the contents start exactly where the label does.
        let main = snippet
            .main_label(labels)
            .and_then(|label| source.read_span(label.inner(), 0, 0).ok());
        let (name, position) = match &main {
            Some(contents) => describe(&**contents),
            None => describe(&*snippet.contents),
        };
        if let Some(name) = name {
            title = title
                .with("[", &none)
                .with(format!("{name}:{position}"), &self.theme.link)
                .with("]", &none);
        } else if snippet.lines.len() > 1 {
            title.push(format!("[{position}]"), &none);
        } else {
            title.push(String::from(c.horizontal).repeat(3), &none);
        }
        title
    }
}

/// A label ready to be drawn.
struct Label {
    /// Its lines, if it has text.
    text: Option<Vec<Line>>,
    span: SourceSpan,
    style: Style,
}

/// How the gutter joins a label that ends on the current line.
#[derive(Clone, Copy, PartialEq)]
enum Joint {
    /// The label has one line.
    Single,
    /// First of several lines.
    First,
    /// Any other line.
    Rest,
}

/// One snippet being drawn.
struct Drawing<'a> {
    graphical: &'a Graphical<'a>,
    labels: &'a [Label],
    number_width: usize,
    /// How many labels spanning several lines are side by side at most.
    depth: usize,
}

impl Drawing<'_> {
    fn characters(&self) -> &Characters {
        self.graphical.characters
    }

    fn horizontal(&self, count: usize) -> String {
        String::from(self.characters().horizontal).repeat(count)
    }

    /// Labels that need the gutter on this line, outermost first.
    fn crossing<'l>(&'l self, line: &'l SourceLine) -> impl Iterator<Item = (usize, &'l Label)> {
        self.labels
            .iter()
            .filter(|label| line.crossed_by(&label.span))
            .enumerate()
    }

    /// A line of source code.
    fn source(&self, line: &SourceLine) -> Line {
        let none = Style::new();
        let number = format!("{:>width$}", line.number, width = self.number_width);
        let mut output = Line::plain(" ")
            .with(number, &self.graphical.theme.line_number)
            .with(format!(" {} ", self.characters().vertical), &none);
        output.append(self.source_gutter(line));
        for (cell, width) in line.widths(self.graphical.tab_width) {
            match cell.char {
                '\t' => output.push(" ".repeat(width), &none),
                c if c.is_control() => output.push(self.characters().control, &none),
                c => output.push(c, &none),
            }
        }
        output
    }

    /// The gutter next to source code, where arrows show starts and ends.
    fn source_gutter(&self, line: &SourceLine) -> Line {
        let mut gutter = Line::new();
        if self.depth == 0 {
            return gutter;
        }
        let c = self.characters();
        let mut space = 3;
        for (index, label) in self.crossing(line) {
            let starts = line.starts(&label.span);
            if starts || line.ends(&label.span) {
                let corner = if starts {
                    c.top_left
                } else if label.text.is_some() {
                    // The label's text comes below, so the line goes on.
                    c.branch_right
                } else {
                    c.bottom_left
                };
                let arm = self.horizontal(self.depth.saturating_sub(index));
                gutter.push(format!("{corner}{arm}{}", c.arrow_right), &label.style);
                space = 1;
                break;
            }
            gutter.push(c.vertical, &label.style);
        }
        let space = space + self.depth.saturating_sub(gutter.width());
        gutter.with(" ".repeat(space), &Style::new())
    }

    /// The start of a line that holds annotations.
    fn annotation(&self, line: &SourceLine, joint: Joint) -> Line {
        let none = Style::new();
        let c = self.characters();
        let mut output = Line::plain(format!(
            " {:width$} {} ",
            "",
            c.annotation,
            width = self.number_width
        ));
        if self.depth == 0 {
            return output;
        }
        let mut columns = 0;
        for (index, label) in self.crossing(line) {
            if line.ends(&label.span) {
                let arm = self.depth.saturating_sub(index) + 2;
                // Labels of several lines have a bar in the last column.
                match joint {
                    Joint::Single => {
                        let arm = self.horizontal(arm);
                        output.push(format!("{}{arm}", c.bottom_left), &label.style);
                    }
                    Joint::First => {
                        let arm = self.horizontal(arm - 1);
                        output.push(format!("{}{arm}", c.bottom_left), &label.style);
                    }
                    Joint::Rest => output.push(" ".repeat(arm), &none),
                }
                columns += arm + 1;
                break;
            }
            output.push(c.vertical, &label.style);
            columns += 1;
        }
        output.with(" ".repeat((self.depth + 3).saturating_sub(columns)), &none)
    }

    /// Everything shown below a line of source code.
    fn annotations(&self, line: &SourceLine) -> Vec<Line> {
        let (within, across): (Vec<_>, Vec<_>) = self
            .labels
            .iter()
            .filter(|label| line.touches(&label.span))
            .partition(|label| line.contains(&label.span));
        let mut lines = Vec::new();
        if !within.is_empty() {
            lines.extend(self.underlined(line, &within));
        }
        for label in across {
            if line.ends(&label.span) && !line.starts(&label.span) {
                lines.extend(self.ending(line, label));
            }
        }
        lines
    }

    /// The text of a label that started on an earlier line.
    fn ending(&self, line: &SourceLine, label: &Label) -> Vec<Line> {
        let c = self.characters();
        let text = label.text.as_deref().unwrap_or_default();
        text.iter()
            .enumerate()
            .map(|(index, text)| {
                let (joint, join) = match (index, label.is_multiline()) {
                    (_, false) => (Joint::Single, c.horizontal),
                    (0, true) => (Joint::First, c.branch_left),
                    (_, true) => (Joint::Rest, c.vertical),
                };
                let mut output = self
                    .annotation(line, joint)
                    .with(join, &label.style)
                    .with(" ", &Style::new());
                output.append(text.clone());
                output
            })
            .collect()
    }

    /// Underlines for the labels within a line, then their text.
    fn underlined(&self, line: &SourceLine, labels: &[&Label]) -> Vec<Line> {
        let c = self.characters();
        let none = Style::new();
        let tab_width = self.graphical.tab_width;
        let mut underlines = self.annotation(line, Joint::Single);
        let mut column = 0;
        let mut joints = Vec::with_capacity(labels.len());
        for label in labels {
            let (offset, length) = (label.span.offset(), label.span.len());
            // Overlapping labels are drawn side by side.
            let start = line.column_start(offset, tab_width).max(column);
            let end = if length == 0 {
                start + 1
            } else {
                line.column_end(offset + length, tab_width).max(start + 1)
            };
            let joint = start.midpoint(end);
            let mark = if length == 0 {
                c.arrow_up
            } else if label.text.is_some() {
                c.underline_label
            } else {
                c.underline
            };
            let line = |count| String::from(c.underline).repeat(count);
            underlines.push(" ".repeat(start - column), &none);
            underlines.push(
                format!("{}{mark}{}", line(joint - start), line(end - joint - 1)),
                &label.style,
            );
            column = end;
            joints.push(joint);
        }

        let mut lines = vec![underlines];
        // From the right, so that no text crosses the bars of the others.
        for (index, label) in labels.iter().enumerate().rev() {
            for (row, text) in label.text.iter().flatten().enumerate() {
                let mut output = self.annotation(line, Joint::Single);
                let mut column = 0;
                for (joint, label) in joints.iter().zip(labels).take(index) {
                    output.push(" ".repeat(joint - column), &none);
                    output.push(c.vertical, &label.style);
                    column = joint + 1;
                }
                output.push(" ".repeat(joints[index] - column), &none);
                let join = match (row, label.is_multiline()) {
                    (_, false) => format!("{}{} ", c.bottom_left, self.horizontal(2)),
                    (0, true) => {
                        format!("{}{}{} ", c.bottom_left, c.horizontal, c.branch_left)
                    }
                    (_, true) => format!("  {} ", c.vertical),
                };
                output.push(join, &label.style);
                output.append(text.clone());
                lines.push(output);
            }
        }
        lines
    }
}

impl Label {
    fn is_multiline(&self) -> bool {
        self.text.as_ref().is_some_and(|lines| lines.len() > 1)
    }
}

/// The name of some source code, and where it starts.
fn describe(contents: &dyn SpanContents<'_>) -> (Option<String>, String) {
    (
        contents.name().map(sanitize_inline),
        format!("{}:{}", contents.line() + 1, contents.column() + 1),
    )
}
