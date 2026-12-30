//! What a process writes to a redirected stderr, for each environment.

use std::process::Command;

use miette::{Diagnostic, Report};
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

/// Not a test of its own: [`stderr`] runs it in a process with another environment.
#[test]
#[ignore = "run by the other tests"]
fn child() {
    miette_console::install().unwrap();
    eprintln!("{:?}", Report::new(Failure));
}

const CHILD: [&str; 4] = ["child", "--exact", "--ignored", "--nocapture"];

/// Remove what CI and developers set, then apply the variables of a test.
fn set_environment(command: &mut Command, vars: &[(&str, &str)]) {
    for name in [
        "FORCE_COLOR",
        "NO_COLOR",
        "CLICOLOR",
        "CLICOLOR_FORCE",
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

#[rstest]
#[case::force_color(&[("FORCE_COLOR", "1")], true)]
#[case::both(&[("FORCE_COLOR", "1"), ("NO_COLOR", "1")], true)]
#[case::clicolor_force(&[("CLICOLOR_FORCE", "1")], true)]
#[case::no_color(&[("NO_COLOR", "1"), ("CLICOLOR_FORCE", "1")], false)]
fn color_variables_apply_to_redirected_output(
    #[case] vars: &[(&str, &str)],
    #[case] colored: bool,
) {
    let output = stderr(vars);
    assert_eq!(output.contains("\u{1b}["), colored, "{output:?}");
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
