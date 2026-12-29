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

fn stderr(vars: &[(&str, &str)]) -> String {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["child", "--exact", "--ignored", "--nocapture"]);
    // CI and developers set some of these.
    for name in [
        "FORCE_COLOR",
        "NO_COLOR",
        "CLICOLOR",
        "CLICOLOR_FORCE",
        "NO_GRAPHICS",
        "FORCE_HYPERLINK",
    ] {
        command.env_remove(name);
    }
    let output = command.envs(vars.iter().copied()).output().unwrap();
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
