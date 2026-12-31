//! Reports have colors in a real Windows console.
//!
//! It has its own test binary, because it replaces stderr and the environment of
//! the process.

#![cfg(windows)]

use std::ptr;

use miette::miette;
use miette_console::ConsoleHandler;
use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};
use windows_sys::Win32::System::Console::{
    AllocConsole, CONSOLE_TEXTMODE_BUFFER, CreateConsoleScreenBuffer, ENABLE_PROCESSED_OUTPUT,
    ENABLE_VIRTUAL_TERMINAL_PROCESSING, ENABLE_WRAP_AT_EOL_OUTPUT, GetConsoleMode, GetStdHandle,
    STD_ERROR_HANDLE, SetConsoleMode, SetStdHandle,
};

/// One test, so that nothing else uses stderr or the environment while it runs.
#[test]
fn a_colored_report_enables_color_sequences_in_the_console_of_stderr() {
    // SAFETY: this binary has one test, so no other thread reads the environment.
    unsafe {
        for name in [
            "CLICOLOR",
            "CLICOLOR_FORCE",
            "FORCE_COLOR",
            "NO_COLOR",
            "NO_GRAPHICS",
            "TERM",
        ] {
            std::env::remove_var(name);
        }
    }
    // SAFETY: every pointer is null where the function allows it, and the handle
    // of stderr is restored below.
    let (previous, console) = unsafe {
        // A test runner can start a process without a console. The call fails
        // when there is one.
        AllocConsole();
        let console = CreateConsoleScreenBuffer(
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            ptr::null(),
            CONSOLE_TEXTMODE_BUFFER,
            ptr::null(),
        );
        assert_ne!(console, INVALID_HANDLE_VALUE, "no console screen buffer");
        let previous = GetStdHandle(STD_ERROR_HANDLE);
        assert_ne!(SetStdHandle(STD_ERROR_HANDLE, console), 0);
        (previous, console)
    };

    // Whether the report has colors, and whether the console then shows them.
    let render = |color: Option<bool>| {
        // A console that does not interpret color sequences, as old ones start.
        let plain = ENABLE_PROCESSED_OUTPUT | ENABLE_WRAP_AT_EOL_OUTPUT;
        // SAFETY: the buffer is open until the process ends.
        assert_ne!(unsafe { SetConsoleMode(console, plain) }, 0);
        let mut handler = ConsoleHandler::builder();
        if let Some(color) = color {
            handler = handler.color(color);
        }
        let report = handler.build().render(&*miette!("file not found"));
        let mut mode = 0;
        // SAFETY: `mode` is valid for writes.
        assert_ne!(unsafe { GetConsoleMode(console, &raw mut mode) }, 0);
        (
            report.contains('\u{1b}'),
            mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0,
        )
    };
    let results = [render(None), render(Some(true)), render(Some(false))];
    // SAFETY: as above, this is the only thread that uses the environment.
    unsafe { std::env::set_var("NO_COLOR", "1") };
    // The builder wins over `NO_COLOR`, so the console has to be enabled too.
    let without_color = [render(None), render(Some(true))];

    // Before the assertions, so that the test harness can report a failure.
    // SAFETY: it restores the handle that stderr had.
    unsafe { SetStdHandle(STD_ERROR_HANDLE, previous) };
    assert_eq!(results, [(true, true), (true, true), (false, false)]);
    assert_eq!(without_color, [(false, false), (true, true)]);
}
