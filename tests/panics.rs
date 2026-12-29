//! What a process that panics writes on stderr.

use std::process::Command;

/// Not a test of its own: [`stderr`] runs it.
#[test]
#[ignore = "run by the other tests"]
fn child() {
    miette_console::install().unwrap();
    miette_console::set_panic_hook();
    panic!("something\u{1b}[31m is wrong");
}

fn stderr(backtrace: &str) -> String {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["child", "--exact", "--ignored", "--nocapture"])
        .env("RUST_BACKTRACE", backtrace)
        .env_remove("RUST_LIB_BACKTRACE")
        .env_remove("FORCE_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .env_remove("NO_GRAPHICS")
        .output()
        .unwrap();
    assert!(!output.status.success());
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn a_panic_is_a_report_with_its_location() {
    let output = stderr("0");
    // Paths have backslashes on Windows, and may wrap at 80 columns.
    let text = output.replace('\\', "/");
    assert!(text.contains("thread `child` panicked at"), "{output}");
    assert!(text.contains("tests/panics.rs:11:5"), "{output}");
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
