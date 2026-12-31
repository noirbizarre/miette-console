//! The default layout against `miette`'s own `fancy` handler.
//!
//! Intended differences, which these comparisons leave out:
//!
//! - lines have no trailing spaces;
//! - without wrapping, the bar next to causes has no gaps;
//! - source code nested below a cause is never wrapped;
//! - related diagnostics drawn as branches keep their causes;
//! - lines break at spaces and hyphens only, not at every Unicode opportunity;
//! - a URL is shown even without a code when links are off;
//! - the narrated report describes causes that are diagnostics in full;
//! - the narrated report only gives labels on the lines they cover, with columns
//!   that exist;
//! - terminal sequences are removed, or made visible in source code (see
//!   `robustness.rs`).

use std::fmt;

use miette::{
    Diagnostic, GraphicalReportHandler, GraphicalTheme, LabeledSpan, NamedSource,
    NarratableReportHandler, Severity, SourceCode, ThemeCharacters, ThemeStyles,
};
use miette_console::ConsoleHandler;
use pretty_assertions::assert_eq;
use rstest::rstest;

/// A diagnostic made of whatever a test needs.
#[derive(Debug, Default)]
struct Sample {
    message: &'static str,
    code: Option<&'static str>,
    url: Option<&'static str>,
    help: Option<&'static str>,
    severity: Option<Severity>,
    source: Option<NamedSource<&'static str>>,
    unnamed: Option<&'static str>,
    labels: Vec<LabeledSpan>,
    cause: Option<Box<Sample>>,
    error: Option<Plain>,
    related: Vec<Sample>,
}

/// An error that is not a diagnostic.
#[derive(Debug)]
struct Plain(&'static str, Option<Box<Plain>>);

impl fmt::Display for Plain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for Plain {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.1.as_deref().map(|error| error as _)
    }
}

impl fmt::Display for Sample {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message)
    }
}

impl std::error::Error for Sample {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.error.as_ref().map(|error| error as _)
    }
}

impl Diagnostic for Sample {
    fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        self.code.map(|code| Box::new(code) as _)
    }
    fn url<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        self.url.map(|url| Box::new(url) as _)
    }
    fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        self.help.map(|help| Box::new(help) as _)
    }
    fn severity(&self) -> Option<Severity> {
        self.severity
    }
    fn source_code(&self) -> Option<&dyn SourceCode> {
        match (&self.source, &self.unnamed) {
            (Some(source), _) => Some(source),
            (None, Some(source)) => Some(source),
            _ => None,
        }
    }
    fn labels(&self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> {
        (!self.labels.is_empty()).then(|| Box::new(self.labels.iter().cloned()) as _)
    }
    fn related<'a>(&'a self) -> Option<Box<dyn Iterator<Item = &'a dyn Diagnostic> + 'a>> {
        (!self.related.is_empty()).then(|| {
            Box::new(
                self.related
                    .iter()
                    .map(|related| related as &dyn Diagnostic),
            ) as _
        })
    }
    fn diagnostic_source(&self) -> Option<&dyn Diagnostic> {
        self.cause.as_deref().map(|cause| cause as _)
    }
}

fn label(text: &str, offset: usize, length: usize) -> LabeledSpan {
    LabeledSpan::new(Some(text.into()), offset, length)
}

fn source(text: &'static str) -> Option<NamedSource<&'static str>> {
    Some(NamedSource::new("src/config.toml", text))
}

const TEXT: &str =
    "one = 1\ntwo = 2\nthree = 3\nfour = 4\nfive = 5\nsix = 6\nseven = 7\neight = 8\n";
const LONG: &str = "this message is much longer than the terminal is wide, so it has to be \
    wrapped-somewhere, and averyveryveryveryveryveryveryveryverylongwordhastobesplit";

fn samples() -> Vec<(&'static str, Sample)> {
    let base = || Sample {
        message: "oops",
        source: source(TEXT),
        ..Sample::default()
    };
    vec![
        (
            "message only",
            Sample {
                message: "oops",
                ..Sample::default()
            },
        ),
        (
            "all text",
            Sample {
                code: Some("app::oops"),
                help: Some("try again\n\nor not"),
                message: "oops\nsecond line",
                ..Sample::default()
            },
        ),
        (
            "long text",
            Sample {
                message: LONG,
                help: Some(LONG),
                error: Some(Plain(LONG, Some(Box::new(Plain("root", None))))),
                ..Sample::default()
            },
        ),
        (
            "url",
            Sample {
                code: Some("app::oops"),
                url: Some("https://example.com"),
                ..base()
            },
        ),
        (
            "warning",
            Sample {
                severity: Some(Severity::Warning),
                ..base()
            },
        ),
        (
            "advice",
            Sample {
                severity: Some(Severity::Advice),
                ..base()
            },
        ),
        (
            "one label",
            Sample {
                labels: vec![label("here", 14, 1)],
                ..base()
            },
        ),
        (
            "no text",
            Sample {
                labels: vec![LabeledSpan::underline(8..11)],
                ..base()
            },
        ),
        (
            "empty span",
            Sample {
                labels: vec![label("here", 14, 0)],
                ..base()
            },
        ),
        (
            "line ending",
            Sample {
                labels: vec![label("here", 15, 1)],
                ..base()
            },
        ),
        (
            "unnamed",
            Sample {
                source: None,
                unnamed: Some("x = 1"),
                labels: vec![label("here", 4, 1)],
                ..base()
            },
        ),
        (
            "unnamed lines",
            Sample {
                source: None,
                unnamed: Some(TEXT),
                labels: vec![label("here", 14, 1)],
                ..base()
            },
        ),
        (
            "same line",
            Sample {
                labels: vec![
                    label("name", 8, 3),
                    label("equals", 12, 1),
                    label("value", 14, 1),
                ],
                ..base()
            },
        ),
        (
            "multiline text",
            Sample {
                labels: vec![label("name\nof it", 8, 3), label("value\nof\nit", 14, 1)],
                ..base()
            },
        ),
        (
            "overlap",
            Sample {
                labels: vec![label("all", 8, 7), label("part", 12, 3)],
                ..base()
            },
        ),
        (
            "primary",
            Sample {
                labels: vec![
                    label("first", 0, 3),
                    LabeledSpan::new_primary_with_span(Some("main".into()), 14..15),
                ],
                ..base()
            },
        ),
        (
            "far apart",
            Sample {
                labels: vec![label("a", 0, 3), label("b", 60, 3)],
                ..base()
            },
        ),
        (
            "spanning",
            Sample {
                labels: vec![label("block", 8, 20)],
                ..base()
            },
        ),
        (
            "spanning without text",
            Sample {
                labels: vec![LabeledSpan::underline(8..28)],
                ..base()
            },
        ),
        (
            "spanning, long text",
            Sample {
                labels: vec![label("a\nb\nc", 8, 20)],
                ..base()
            },
        ),
        (
            "nested spans",
            Sample {
                labels: vec![
                    label("outer", 0, 45),
                    label("inner", 8, 20),
                    label("value", 22, 1),
                ],
                ..base()
            },
        ),
        (
            "crossing spans",
            Sample {
                labels: vec![label("a", 0, 20), label("b\nc", 8, 30)],
                ..base()
            },
        ),
        (
            "tabs and wide text",
            Sample {
                source: source("\tkey\t= \"漢字\"\n"),
                labels: vec![label("key", 1, 3), label("value", 7, 8)],
                ..base()
            },
        ),
        (
            "crlf",
            Sample {
                source: source("a = 1\r\nb = 2\r\nc = 3"),
                labels: vec![label("b", 7, 1), label("c", 18, 1)],
                ..base()
            },
        ),
        (
            "empty source",
            Sample {
                source: source(""),
                labels: vec![label("x", 0, 0)],
                ..base()
            },
        ),
        (
            "causes",
            Sample {
                cause: Some(Box::new(Sample {
                    message: "cause",
                    code: Some("app::cause"),
                    help: Some("help"),
                    labels: vec![label("here", 14, 1)],
                    cause: Some(Box::new(Sample {
                        message: "inner",
                        error: Some(Plain("root\nof all", None)),
                        ..Sample::default()
                    })),
                    ..Sample::default()
                })),
                ..base()
            },
        ),
        (
            "related",
            Sample {
                related: vec![
                    Sample {
                        message: "first",
                        code: Some("app::first"),
                        labels: vec![label("here", 14, 1)],
                        error: Some(Plain("why", None)),
                        ..Sample::default()
                    },
                    Sample {
                        message: "second",
                        severity: Some(Severity::Warning),
                        related: vec![Sample {
                            message: "third",
                            ..Sample::default()
                        }],
                        ..Sample::default()
                    },
                ],
                ..base()
            },
        ),
    ]
}

/// The only normalisation: see the first intended difference.
fn trimmed(text: &str) -> String {
    text.lines()
        .flat_map(|line| [line.trim_end(), "\n"])
        .collect()
}

#[rstest]
fn the_layout_is_that_of_fancy(
    #[values(true, false)] unicode: bool,
    #[values(80, 40)] width: usize,
    #[values(true, false)] wrap_lines: bool,
    #[values(0, 1, 3)] context_lines: usize,
) {
    let characters = if unicode {
        ThemeCharacters::unicode()
    } else {
        ThemeCharacters::ascii()
    };
    let fancy = GraphicalReportHandler::new_themed(GraphicalTheme {
        characters,
        styles: ThemeStyles::none(),
    })
    .with_width(width)
    .with_wrap_lines(wrap_lines)
    .with_context_lines(context_lines)
    .with_footer("the footer".into())
    .with_links(false);
    let ours = ConsoleHandler::builder()
        .color(false)
        .links(false)
        .narrated(false)
        .unicode(unicode)
        .width(width)
        .wrap_lines(wrap_lines)
        .context_lines(context_lines)
        .footer("the footer")
        .build();
    for (name, sample) in samples() {
        if name == "causes" && !wrap_lines {
            continue;
        }
        let mut expected = String::new();
        fancy.render_report(&mut expected, &sample).unwrap();
        assert_eq!(ours.render(&sample), trimmed(&expected), "{name}");
    }
}

#[rstest]
fn the_narration_is_that_of_miette(#[values(0, 1, 3)] context_lines: usize) {
    let miette = NarratableReportHandler::new()
        .with_context_lines(context_lines)
        .with_footer("the footer".into());
    let ours = ConsoleHandler::builder()
        .narrated(true)
        .context_lines(context_lines)
        .footer("the footer")
        .build();
    for (name, sample) in samples() {
        // miette gives impossible columns there, such as `columns 1 to 0`, and
        // only the message of causes.
        if ["line ending", "far apart", "causes"].contains(&name) {
            continue;
        }
        let mut expected = String::new();
        miette.render_report(&mut expected, &sample).unwrap();
        assert_eq!(ours.render(&sample), expected, "{name}");
    }
}

// The samples have no marked text, the only exception: colors replace its
// backticks, which `customization.rs` tests.
#[test]
fn colors_change_nothing_but_the_escape_sequences() {
    let builder = || {
        ConsoleHandler::builder()
            .links(false)
            .narrated(false)
            .unicode(true)
            .width(40)
    };
    for (name, sample) in samples() {
        let colored = builder().color(true).build().render(&sample);
        let plain = builder().color(false).build().render(&sample);
        assert!(colored.contains('\u{1b}'), "{name}");
        assert!(!plain.contains('\u{1b}'), "{name}");
        // Trailing spaces cannot hide inside a style either.
        assert_eq!(console::strip_ansi_codes(&colored), plain, "{name}");
    }
}

#[test]
fn a_narrated_label_is_only_on_the_lines_it_covers() {
    let sample = Sample {
        message: "oops",
        source: source(TEXT),
        labels: vec![label("a", 0, 3), label("b", 48, 3)],
        ..Sample::default()
    };
    let handler = ConsoleHandler::builder().narrated(true).build();
    assert_eq!(
        handler.render(&sample),
        "oops
    Diagnostic severity: error
Begin snippet for src/config.toml starting at line 1, column 1

snippet line 1: one = 1
    label at line 1, columns 1 to 3: a
snippet line 2: two = 2
Begin snippet for src/config.toml starting at line 5, column 1

snippet line 5: five = 5
snippet line 6: six = 6
    label at line 6, columns 5 to 7: b
snippet line 7: seven = 7
"
    );
}

#[test]
fn a_narrated_cause_that_is_a_diagnostic_is_described_in_full() {
    let sample = Sample {
        message: "failed",
        code: Some("app::failed"),
        source: source(TEXT),
        cause: Some(Box::new(Sample {
            message: "outer cause",
            code: Some("app::outer"),
            url: Some("https://example.com"),
            help: Some("outer help"),
            // Without a source of its own, it uses that of the error.
            labels: vec![label("here", 14, 1)],
            cause: Some(Box::new(Sample {
                message: "inner cause",
                help: Some("inner help"),
                related: vec![Sample {
                    message: "beside",
                    ..Sample::default()
                }],
                ..Sample::default()
            })),
            ..Sample::default()
        })),
        ..Sample::default()
    };
    let handler = ConsoleHandler::builder().narrated(true).build();
    assert_eq!(
        handler.render(&sample),
        "failed
    Diagnostic severity: error
    Caused by: outer cause
Begin cause snippet for src/config.toml starting at line 1, column 1

snippet line 1: one = 1
snippet line 2: two = 2
    label at line 2, column 7: here
snippet line 3: three = 3
cause help: outer help
cause code: app::outer
For more details on the cause, see:
https://example.com
    Caused by: inner cause
cause help: inner help

Error: beside
    Diagnostic severity: error

diagnostic code: app::failed
"
    );
}
