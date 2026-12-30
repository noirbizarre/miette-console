//! What a process that panics writes on stderr.

use std::process::{Command, Stdio};

use rstest::rstest;

/// Not a test of its own: the others run it.
#[test]
#[ignore = "run by the other tests"]
fn child() {
    miette_console::install().unwrap();
    miette_console::set_panic_hook();
    panic!("something\u{1b}[31m is wrong");
}

/// The process that runs [`child`].
fn command(backtrace: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["child", "--exact", "--ignored", "--nocapture"])
        .env("RUST_BACKTRACE", backtrace)
        .env_remove("RUST_LIB_BACKTRACE")
        .env_remove("FORCE_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .env_remove("NO_GRAPHICS");
    command
}

fn stderr(backtrace: &str) -> String {
    let output = command(backtrace).output().unwrap();
    assert!(!output.status.success());
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn a_panic_is_a_report_with_its_location() {
    let output = stderr("0");
    // Paths have backslashes on Windows, and may wrap at 80 columns.
    let text = output.replace('\\', "/");
    assert!(text.contains("thread `child` panicked at"), "{output}");
    assert!(text.contains("tests/panics.rs:13:5"), "{output}");
    assert!(text.contains("something is wrong"), "{output}");
    assert!(text.contains("help: set `RUST_BACKTRACE=1` to show a backtrace"));
    assert!(!text.contains("Backtrace:"), "{output}");
}

#[test]
fn a_backtrace_replaces_the_help() {
    let output = stderr("1");
    assert!(output.contains("\nBacktrace:\n"), "{output}");
    assert!(output.contains("panics::child"), "{output}");
    assert!(!output.contains("help:"), "{output}");
}

/// A panic in the hook would abort, which changes the exit code.
#[rstest]
#[case::report("0")]
#[case::report_and_backtrace("1")]
fn a_panic_does_not_abort_when_stderr_cannot_be_written_to(#[case] backtrace: &str) {
    // A pipe that nobody reads: every write fails, on every operating system.
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let status = command(backtrace)
        .stdout(Stdio::null())
        .stderr(writer)
        .status()
        .unwrap();
    // How a test harness exits when a test fails, here because of the panic.
    assert_eq!(status.code(), Some(101), "{status}");
}
