//! The report in sentences, for screen readers and `NO_GRAPHICS`.
//!
//! Adapted from `miette`'s `NarratableReportHandler` (Apache-2.0) and modified, see
//! `NOTICE`.
//!
//! That handler is not used directly because it panics on source code that is
//! not UTF-8, fails on unreadable labels, and lets terminal sequences through.

use miette::{Diagnostic, LabeledSpan, Severity, SourceCode};

use crate::Element;
use crate::graphical::{Cause, causes, severity};
use crate::prose::Prose;
use crate::source::{self, Place};
use crate::text::sanitize_inline;

#[derive(Clone, Copy)]
pub(crate) struct Narrated<'a> {
    pub(crate) context_lines: usize,
    pub(crate) prose: Prose<'a>,
    pub(crate) causes: bool,
}

impl Narrated<'_> {
    pub(crate) fn report(&self, diagnostic: &dyn Diagnostic, footer: Option<&str>) -> String {
        let mut output = Vec::new();
        self.message(diagnostic, &mut output);
        self.causes(diagnostic, &mut output);
        self.details(diagnostic, diagnostic.source_code(), &mut output);
        if let Some(footer) = footer {
            output.push(self.prose.plain(footer, Element::Footer));
        }
        output.push(String::new());
        output.join("\n")
    }

    fn message(&self, diagnostic: &dyn Diagnostic, output: &mut Vec<String>) {
        output.push(self.prose.plain(diagnostic, Element::Message));
        output.push(format!(
            "    Diagnostic severity: {}",
            match severity(diagnostic) {
                Severity::Error => "error",
                Severity::Warning => "warning",
                Severity::Advice => "advice",
            }
        ));
    }

    fn causes(&self, diagnostic: &dyn Diagnostic, output: &mut Vec<String>) {
        if !self.causes {
            return;
        }
        for cause in causes(diagnostic) {
            let text = match cause {
                Cause::Diagnostic(diagnostic) => self.prose.plain(diagnostic, Element::Cause),
                Cause::Error(error) => self.prose.plain(error, Element::Cause),
            };
            output.push(format!("    Caused by: {text}"));
        }
    }

    fn details(
        &self,
        diagnostic: &dyn Diagnostic,
        source: Option<&dyn SourceCode>,
        output: &mut Vec<String>,
    ) {
        if let (Some(source), Some(labels)) = (source, diagnostic.labels()) {
            self.snippets(source, labels.collect(), output);
        }
        if let Some(help) = diagnostic.help() {
            output.push(format!(
                "diagnostic help: {}",
                self.prose.plain(help, Element::Help)
            ));
        }
        if let Some(code) = diagnostic.code() {
            output.push(format!("diagnostic code: {}", self.prose.inline(code)));
        }
        if let Some(url) = diagnostic.url() {
            output.push(format!(
                "For more details, see:\n{}",
                self.prose.inline(url)
            ));
        }
        let Some(related) = diagnostic.related() else {
            return;
        };
        output.push(String::new());
        for diagnostic in related {
            let start = output.len();
            self.message(diagnostic, output);
            let title = match severity(diagnostic) {
                Severity::Error => "Error",
                Severity::Warning => "Warning",
                Severity::Advice => "Advice",
            };
            output[start] = format!("{title}: {}", output[start]);
            output.push(String::new());
            self.causes(diagnostic, output);
            self.details(diagnostic, diagnostic.source_code().or(source), output);
        }
    }

    fn snippets(
        &self,
        source: &dyn SourceCode,
        mut labels: Vec<LabeledSpan>,
        output: &mut Vec<String>,
    ) {
        labels.sort_by_key(LabeledSpan::offset);
        let snippets = match source::snippets(source, &labels, self.context_lines) {
            Ok(snippets) => snippets,
            Err(failure) => {
                output.push(format!(
                    "Failed to read contents for label {} (offset: {}, length: {}): {}",
                    self.prose.inline(failure.label.label().unwrap_or("<none>")),
                    failure.label.offset(),
                    failure.label.len(),
                    sanitize_inline(&failure.error.to_string()),
                ));
                return;
            }
        };
        for snippet in snippets {
            let contents = &snippet.contents;
            let name = contents
                .name()
                .map(|name| format!(" for {}", sanitize_inline(name)))
                .unwrap_or_default();
            output.push(format!(
                "Begin snippet{name} starting at line {}, column {}\n",
                contents.line() + 1,
                contents.column() + 1
            ));
            for (index, line) in snippet.lines.iter().enumerate() {
                let number = line.number;
                let text: String = line
                    .text()
                    .chars()
                    .map(|c| match c {
                        '\t' => c,
                        c if c.is_control() => char::REPLACEMENT_CHARACTER,
                        c => c,
                    })
                    .collect();
                output.push(format!("snippet line {number}: {text}"));
                for label in &labels {
                    let place = match line.place(label.inner(), index + 1 == snippet.lines.len()) {
                        Some(Place::Within { first, last }) if first == last => {
                            format!("label at line {number}, column {first}")
                        }
                        Some(Place::Within { first, last }) => {
                            format!("label at line {number}, columns {first} to {last}")
                        }
                        Some(Place::Starts { first }) => {
                            format!("label starting at line {number}, column {first}")
                        }
                        Some(Place::Ends { last }) => {
                            format!("label ending at line {number}, column {last}")
                        }
                        None => continue,
                    };
                    let text = label
                        .label()
                        .map(|text| format!(": {}", self.prose.plain(text, Element::Label)))
                        .unwrap_or_default();
                    output.push(format!("    {place}{text}"));
                }
            }
        }
    }
}
