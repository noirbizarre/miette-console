//! Reports about unusual input, which must neither fail nor reach the terminal raw.

use miette::{LabeledSpan, NamedSource, Report, miette};
use miette_console::{Builder, MietteConsoleHandler};
use pretty_assertions::assert_eq;
use rstest::rstest;

fn plain() -> Builder {
    MietteConsoleHandler::builder()
        .color(false)
        .links(false)
        .narrated(false)
        .unicode(true)
        .width(80)
}

const ATTACK: &str = "a\u{1b}[31mb\u{1b}]8;;https://evil\u{1b}\\c\u{9b}2J\u{7}";

fn hostile() -> Report {
    miette!(
        code = ATTACK,
        url = ATTACK,
        help = ATTACK,
        labels = vec![LabeledSpan::at(0..1, ATTACK)],
        "{ATTACK}"
    )
    .with_source_code(NamedSource::new(ATTACK, ATTACK))
}

#[rstest]
fn control_characters_never_reach_the_output(#[values(true, false)] narrated: bool) {
    let output = plain().narrated(narrated).build().render(&*hostile());
    assert!(
        !output.contains(|c: char| c.is_control() && c != '\n'),
        "{output:?}"
    );
}

#[test]
fn an_escape_in_source_code_is_visible_and_keeps_labels_aligned() {
    let report = miette!(labels = vec![LabeledSpan::at(5..6, "here")], "oops")
        .with_source_code("\u{1b}[31mx");
    assert_eq!(
        plain().build().render(&*report),
        "  × oops
   ╭────
 1 │ \u{fffd}[31mx
   ·      ┬
   ·      ╰── here
   ╰────
"
    );
}

#[rstest]
fn source_code_that_is_not_utf8_is_shown(#[values(true, false)] narrated: bool) {
    let report = miette!(labels = vec![LabeledSpan::at(2..3, "here")], "oops")
        .with_source_code(b"a\xffb".to_vec());
    let output = plain().narrated(narrated).build().render(&*report);
    assert!(output.contains("a\u{fffd}b"), "{output}");
    assert!(output.contains("here"), "{output}");
}

#[rstest]
fn an_unreadable_label_does_not_hide_the_message(#[values(true, false)] narrated: bool) {
    let report = miette!(
        help = "still here",
        labels = vec![LabeledSpan::at(50..51, "outside")],
        "oops"
    )
    .with_source_code("short");
    let output = plain().narrated(narrated).build().render(&*report);
    assert!(output.contains("oops"), "{output}");
    assert!(
        output.contains("Failed to read contents for label"),
        "{output}"
    );
    assert!(output.contains("still here"), "{output}");
}

#[rstest]
fn very_narrow_terminals_are_supported(#[values(0, 1, 2, 5, 9)] width: usize) {
    let report = miette!("root").wrap_err("middle").wrap_err("漢字 top");
    let output = plain()
        .width(width)
        .nest_related(true)
        .build()
        .render(&*report);
    assert!(output.contains('漢'), "{output}");
}

#[test]
fn a_link_covers_the_code_without_showing_its_address() {
    let report = miette!(code = "app::oops", url = "https://example.com", "oops");
    let output = plain().links(true).build().render(&*report);
    assert_eq!(
        output,
        "\u{1b}]8;;https://example.com\u{1b}\\app::oops (link)\u{1b}]8;;\u{1b}\\\n\n  × oops\n"
    );
}

#[test]
fn a_url_without_a_code_is_shown_when_links_are_off() {
    let report = miette!(url = "https://example.com", "oops");
    let output = plain().build().render(&*report);
    assert_eq!(output, "(https://example.com)\n\n  × oops\n");
}
