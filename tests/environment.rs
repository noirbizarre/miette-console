//! What a process writes to a redirected stderr, for each environment.

use std::process::Command;

use console_colors::{ColorChoice, set_color_choice};
use miette::{Diagnostic, NamedSource, Report, SourceSpan};
use miette_console::{ConsoleHandler, SyntectHighlighter};
use rstest::rstest;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
#[error("cannot read the file")]
#[diagnostic(
    code(app::read),
    url("https://example.com/read"),
    help("check the path")
)]
struct Failure;

#[derive(Debug, Error, Diagnostic)]
#[error("cannot compile")]
struct Snippet {
    #[source_code]
    code: NamedSource<&'static str>,
    #[label]
    span: SourceSpan,
}

/// What the application of [`child`] does before its error, as a list of words.
const APPLICATION: &str = "MIETTE_CONSOLE_TEST";

/// Not a test of its own: [`stderr`] runs it in a process with another environment.
#[test]
#[ignore = "run by the other tests"]
fn child() {
    let application = std::env::var(APPLICATION).unwrap_or_default();
    let mut handler = ConsoleHandler::builder();
    let mut highlight = false;
    for word in application.split_whitespace() {
        match word {
            "choice=always" => set_color_choice(ColorChoice::Always),
            "choice=never" => set_color_choice(ColorChoice::Never),
            "console=on" => console::set_colors_enabled_stderr(true),
            "console=off" => console::set_colors_enabled_stderr(false),
            "builder=on" => handler = handler.color(true),
            "builder=off" => handler = handler.color(false),
            "highlight" => highlight = true,
            _ => panic!("unknown word: {word}"),
        }
    }
    if highlight {
        handler = handler.highlighter(SyntectHighlighter::default());
    }
    handler.build().install().unwrap();
    let report = if highlight {
        Report::new(Snippet {
            code: NamedSource::new("main.rs", "fn main() {}"),
            span: (0, 2).into(),
        })
    } else {
        Report::new(Failure)
    };
    eprintln!("{report:?}");
}

const CHILD: [&str; 4] = ["child", "--exact", "--ignored", "--nocapture"];

/// Remove what CI and developers set, then apply the variables of a test.
fn set_environment(command: &mut Command, vars: &[(&str, &str)]) {
    for name in [
        "FORCE_COLOR",
        "NO_COLOR",
        "CLICOLOR",
        "CLICOLOR_FORCE",
        "COLORTERM",
        "TERM",
        "TERM_PROGRAM",
        "CI",
        APPLICATION,
        "NO_GRAPHICS",
        "FORCE_HYPERLINK",
        "LC_ALL",
        "LC_CTYPE",
        "LANG",
    ] {
        command.env_remove(name);
    }
    command.envs(vars.iter().copied());
}

fn stderr(vars: &[(&str, &str)]) -> String {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(CHILD);
    set_environment(&mut command, vars);
    let output = command.output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn redirected_output_has_no_escape_sequences() {
    let output = stderr(&[]);
    assert!(!output.contains('\u{1b}'), "{output:?}");
    assert!(output.contains("app::read (https://example.com/read)"));
    assert!(output.contains("cannot read the file"));
    assert!(output.contains("help: check the path"));
}

// The rules are those of `console-colors`, which tests all of them. These cases
// are the ones that users of this crate would notice if it stopped following them.
#[rstest]
#[case::force_color(&[("FORCE_COLOR", "1")], true)]
#[case::force_color_zero(&[("FORCE_COLOR", "0"), ("CLICOLOR_FORCE", "1")], false)]
#[case::force_color_false(&[("FORCE_COLOR", "false"), ("CLICOLOR_FORCE", "1")], false)]
#[case::no_color_beats_force_color(&[("FORCE_COLOR", "1"), ("NO_COLOR", "1")], false)]
#[case::empty_no_color_is_unset(&[("FORCE_COLOR", "1"), ("NO_COLOR", "")], true)]
#[case::clicolor_force(&[("CLICOLOR_FORCE", "1")], true)]
#[case::empty_clicolor_force_is_unset(&[("CLICOLOR_FORCE", "")], false)]
#[case::no_color(&[("NO_COLOR", "1"), ("CLICOLOR_FORCE", "1")], false)]
#[case::recorded_always(&[(APPLICATION, "choice=always"), ("NO_COLOR", "1")], true)]
#[case::recorded_never(&[(APPLICATION, "choice=never"), ("FORCE_COLOR", "1")], false)]
#[case::builder_on_beats_the_choice(&[(APPLICATION, "choice=never builder=on")], true)]
#[case::builder_off_beats_the_choice(&[(APPLICATION, "choice=always builder=off")], false)]
#[case::console_cannot_turn_colors_on(&[(APPLICATION, "console=on")], false)]
#[case::console_cannot_turn_colors_off(
    &[(APPLICATION, "console=off"), ("FORCE_COLOR", "1")],
    true
)]
fn the_environment_and_the_application_select_colors(
    #[case] vars: &[(&str, &str)],
    #[case] colored: bool,
) {
    let output = stderr(vars);
    assert_eq!(output.contains("\u{1b}["), colored, "{output:?}");
}

#[rstest]
#[case::truecolor(&[("FORCE_COLOR", "3")], true)]
#[case::palette(&[("FORCE_COLOR", "2"), ("COLORTERM", "truecolor")], false)]
#[case::detected(&[("FORCE_COLOR", "true"), ("COLORTERM", "truecolor")], true)]
#[case::nothing_detected(&[(APPLICATION, "highlight builder=on")], false)]
fn the_detected_level_selects_the_colors_of_highlighting(
    #[case] vars: &[(&str, &str)],
    #[case] truecolor: bool,
) {
    let mut vars = vars.to_vec();
    if !vars.iter().any(|(name, _)| *name == APPLICATION) {
        vars.push((APPLICATION, "highlight"));
    }
    let output = stderr(&vars);
    assert_eq!(output.contains("\u{1b}[38;2;"), truecolor, "{output:?}");
    // The code has colors either way.
    assert!(output.contains("\u{1b}[38;"), "{output:?}");
}

#[rstest]
#[case("1", true)]
#[case("0", false)]
fn no_graphics_selects_the_narrated_report(#[case] value: &str, #[case] narrated: bool) {
    let output = stderr(&[("NO_GRAPHICS", value), ("FORCE_COLOR", "1")]);
    assert_eq!(output.contains("Diagnostic severity: error"), narrated);
    assert_eq!(output.contains('\u{1b}'), !narrated);
}

#[test]
fn redirected_output_is_drawn_with_unicode_in_any_locale() {
    let output = stderr(&[("LC_ALL", "C")]);
    assert!(output.contains("× cannot read the file"), "{output}");
}

/// What the child writes to a terminal, which `script` provides. Only the
/// `script` of Linux takes these arguments.
#[cfg(target_os = "linux")]
fn terminal(vars: &[(&str, &str)]) -> String {
    let mut command = Command::new("script");
    let line = format!(r#""$CHILD" {}"#, CHILD.join(" "));
    command.args(["--quiet", "--return", "--command", &line, "/dev/null"]);
    set_environment(&mut command, &[("TERM", "xterm"), ("NO_COLOR", "1")]);
    command
        .envs(vars.iter().copied())
        // The path of the test is not quoted into the command line.
        .env("CHILD", std::env::current_exe().unwrap())
        .env("SHELL", "/bin/sh");
    let output = command.output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[cfg(target_os = "linux")]
#[rstest]
#[case::lang(&[("LANG", "en_US.UTF-8")], true)]
#[case::other_spelling(&[("LANG", "en_US.utf8")], true)]
#[case::lc_ctype(&[("LC_CTYPE", "C.UTF-8")], true)]
#[case::lc_all(&[("LC_ALL", "C.UTF-8")], true)]
#[case::lc_ctype_beats_lang(&[("LC_CTYPE", "C"), ("LANG", "C.UTF-8")], false)]
#[case::lc_all_beats_lc_ctype(&[("LC_ALL", "C"), ("LC_CTYPE", "C.UTF-8")], false)]
#[case::no_locale(&[], false)]
#[case::linux_console(&[("LANG", "C.UTF-8"), ("TERM", "linux")], false)]
fn the_locale_selects_the_drawings_of_a_terminal(
    #[case] vars: &[(&str, &str)],
    #[case] unicode: bool,
) {
    let output = terminal(vars);
    let message = if unicode {
        "× cannot read the file"
    } else {
        "x cannot read the file"
    };
    assert!(output.contains(message), "{output:?}");
}
