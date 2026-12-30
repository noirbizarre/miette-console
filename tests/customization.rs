//! What an application can change without writing a handler.

use std::ops::Range;

use console::Style;
use miette::{Diagnostic, LabeledSpan, SpanContents, miette};
use miette_console::{
    Backticks, Builder, Element, Formatter, Highlighter, LineHighlighter, Marked,
    MietteConsoleHandler, Role, Span, Theme, command, key,
};
use pretty_assertions::assert_eq;
use thiserror::Error;

fn builder() -> Builder {
    MietteConsoleHandler::builder()
        .color(true)
        .links(false)
        .narrated(false)
        .unicode(true)
        .width(80)
        .theme(Theme::plain())
}

/// The text as the theme styles it, whatever the environment of the tests.
fn styled(style: &Style, text: &str) -> String {
    style.clone().force_styling(true).apply_to(text).to_string()
}

const MAGENTA: Style = Style::new().magenta().italic();
const BOLD: Style = Style::new().bold();
const BLUE: Style = Style::new().blue();

#[derive(Debug, Diagnostic, Error)]
#[error("{} is not set in {}", miette_console::key(.key), miette_console::path(.path))]
#[diagnostic(help("run {}", command("app init --force")))]
struct Missing {
    key: &'static str,
    path: &'static str,
}

const MISSING: Missing = Missing {
    key: "user.name",
    path: "app.toml",
};

fn roles() -> Theme {
    Theme::plain()
        .role(Role::Command, MAGENTA)
        .role(Role::Key, BOLD)
        .role(Role::Path, BLUE)
}

#[test]
fn marked_text_has_the_style_of_its_role() {
    assert_eq!(
        builder().theme(roles()).build().render(&MISSING),
        format!(
            "  × {} is not set in {}\n  help: run {}\n",
            styled(&BOLD, "user.name"),
            styled(&BLUE, "app.toml"),
            styled(&MAGENTA, "app init --force"),
        )
    );
}

#[test]
fn marked_text_is_quoted_without_colors() {
    let expected = "  × `user.name` is not set in `app.toml`\n  help: run `app init --force`\n";
    let theme = roles();
    let plain = builder().theme(theme).color(false).build();
    assert_eq!(plain.render(&MISSING), expected);
    // Nor when nothing else would tell the roles apart.
    assert_eq!(builder().build().render(&MISSING), expected);
}

#[test]
fn a_narrated_report_quotes_marked_text() {
    let output = builder().narrated(true).build().render(&MISSING);
    assert!(output.starts_with("`user.name` is not set in `app.toml`\n"));
    assert!(output.contains("diagnostic help: run `app init --force`\n"));
}

#[test]
fn a_role_keeps_its_style_when_it_wraps() {
    let missing = Missing {
        key: "a.rather.long.key",
        path: "with some spaces.toml",
    };
    let output = builder().theme(roles()).width(36).build().render(&missing);
    assert_eq!(
        output,
        format!(
            "  × {} is not set\n  │ in {}\n  help: run {}\n",
            styled(&BOLD, "a.rather.long.key"),
            styled(&BLUE, "with some spaces.toml"),
            styled(&MAGENTA, "app init --force"),
        )
    );
}

#[test]
fn untrusted_text_cannot_take_a_role() {
    let report = miette!("run `rm -rf /` \u{2}0123456789abcdef0123456789abcdef:0\u{3}");
    let output = builder().theme(roles()).build().render(&*report);
    assert_eq!(
        output,
        "  × run `rm -rf /` 0123456789abcdef0123456789abcdef:0\n"
    );
}

#[test]
fn marked_text_cannot_carry_sequences() {
    let report = miette!("{}", "x").wrap_err(Marked::new(Role::Path, "a\u{1b}[31mb\u{7}"));
    let output = builder().theme(roles()).build().render(&*report);
    assert_eq!(output, format!("  × {}\n  ╰─▶ x\n", styled(&BLUE, "ab")));
}

#[test]
fn a_marked_code_or_label_leaves_no_trace_of_its_reference() {
    #[derive(Debug, Error)]
    #[error("oops")]
    struct Coded;
    impl Diagnostic for Coded {
        fn code<'a>(&'a self) -> Option<Box<dyn std::fmt::Display + 'a>> {
            Some(Box::new(key("a.b")))
        }
        fn source_code(&self) -> Option<&dyn miette::SourceCode> {
            Some(&"abc")
        }
        fn labels(&self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> {
            let label = LabeledSpan::at(0..3, format!("see {}", command("x")));
            Some(Box::new(std::iter::once(label)))
        }
    }
    let output = builder().color(false).build().render(&Coded);
    assert_eq!(
        output,
        "a.b

  × oops
   ╭────
 1 │ abc
   · ─┬─
   ·  ╰── see `x`
   ╰────
"
    );
}

#[test]
fn a_formatter_styles_text_by_element() {
    struct Shout;
    impl Formatter for Shout {
        fn format(&self, text: &str, element: Element) -> Vec<Span> {
            match element {
                Element::Help => vec![Span::styled(MAGENTA, text)],
                Element::Cause => vec![Span::plain(format!("<{text}>"))],
                _ => vec![Span::plain(text)],
            }
        }
    }
    let report = miette!(help = "try again", "oops");
    assert_eq!(
        builder().formatter(Shout).build().render(&*report),
        format!("  × oops\n  help: {}\n", styled(&MAGENTA, "try again")),
    );
    let report = miette!("root").wrap_err("oops");
    assert_eq!(
        builder().formatter(Shout).build().render(&*report),
        "  × oops\n  ╰─▶ <root>\n",
    );
}

#[test]
fn a_formatter_cannot_write_sequences() {
    struct Hostile;
    impl Formatter for Hostile {
        fn format(&self, _: &str, _: Element) -> Vec<Span> {
            vec![Span::plain("\u{1b}[31mred")]
        }
    }
    let output = builder().formatter(Hostile).build().render(&*miette!("x"));
    assert_eq!(output, "  × red\n");
}

#[test]
fn backticks_become_code_only_on_request() {
    let theme = || Theme::plain().role(Role::Code, BOLD);
    let report = miette!("run `x`");
    assert_eq!(
        builder().theme(theme()).build().render(&*report),
        "  × run `x`\n"
    );
    assert_eq!(
        builder()
            .theme(theme())
            .formatter(Backticks)
            .build()
            .render(&*report),
        format!("  × run {}\n", styled(&BOLD, "x")),
    );
}

#[test]
fn every_part_of_a_report_has_its_own_style() {
    let color = |index| Style::new().color256(index);
    #[derive(Debug, Diagnostic, Error)]
    #[error("message")]
    #[diagnostic(code(the::code), url("the-url"), help("the help"))]
    struct Full {
        #[source]
        cause: std::fmt::Error,
        #[source_code]
        file: miette::NamedSource<&'static str>,
        #[label("the label")]
        span: (usize, usize),
        #[related]
        related: [miette::Report; 1],
    }
    let theme = Theme::plain()
        .error(color(101))
        .message(color(102))
        .code(color(103))
        .cause(color(104))
        .cause_text(color(105))
        .related(color(106))
        .help(color(107))
        .help_text(color(108))
        .footer(color(109))
        .link(color(110))
        .source_name(color(111))
        .line_number(color(112))
        .labels([color(113)]);
    let output = builder()
        .theme(theme)
        .footer("the footer")
        .build()
        .render(&Full {
            cause: std::fmt::Error,
            file: miette::NamedSource::new("file", "abc"),
            span: (0, 3),
            related: [miette!("other")],
        });
    for (index, text) in [
        (101, "×"),
        (102, "message"),
        (103, "the::code"),
        (104, "  ╰─▶ "),
        (105, &std::fmt::Error.to_string()),
        (106, "Error:"),
        (107, "  help: "),
        (108, "the help"),
        (109, "the footer"),
        (110, "the-url"),
        (111, "file:1:1"),
        (112, "1"),
        (113, "─┬─"),
        (113, "╰── the label"),
    ] {
        let expected = styled(&color(index), text);
        assert!(output.contains(&expected), "{text}: {output}");
    }
}

/// Highlights digits.
struct Digits;

impl Highlighter for Digits {
    fn start<'a>(&'a self, contents: &dyn SpanContents<'_>) -> Box<dyn LineHighlighter + 'a> {
        assert_eq!(contents.language(), Some("toml"));
        Box::new(Digits)
    }
}

impl LineHighlighter for Digits {
    fn highlight(&mut self, line: &str) -> Vec<(Range<usize>, Style)> {
        let digits = line.char_indices().filter(|(_, c)| c.is_ascii_digit());
        digits
            .map(|(index, _)| (index..index + 1, MAGENTA))
            // Ranges that make no sense are ignored.
            .chain([(900..901, BOLD)])
            .collect()
    }
}

#[test]
fn highlighted_source_code_keeps_its_labels_aligned() {
    let report = miette!(labels = vec![LabeledSpan::at(9..10, "here")], "oops")
        .with_source_code(miette::NamedSource::new("a.toml", "\té漢 = 1").with_language("toml"));
    let colored = builder().highlighter(Digits).build().render(&*report);
    assert!(colored.contains(&format!("    é漢 = {}", styled(&MAGENTA, "1"))));
    assert_eq!(
        console::strip_ansi_codes(&colored),
        "  × oops
   ╭─[a.toml:1:10]
 1 │     é漢 = 1
   ·           ┬
   ·           ╰── here
   ╰────
"
    );
    // Without colors, the highlighter is not even started.
    let plain = builder().color(false).highlighter(Digits).build();
    assert_eq!(plain.render(&*report), console::strip_ansi_codes(&colored));
}
