//! Panics shown as reports.

use std::backtrace::{Backtrace, BacktraceStatus};
use std::fmt;
use std::io::Write;
use std::panic::PanicHookInfo;

use miette::{Diagnostic, Report};

/// Show panics like other errors, on stderr.
///
/// It replaces `miette::set_panic_hook`, which needs the `fancy` feature. Install
/// the handler first: panics are rendered by the one that is in use, and without
/// any, `miette` uses its own.
///
/// ```
/// fn main() -> miette::Result<()> {
///     miette_console::install()?;
///     miette_console::set_panic_hook();
///     Ok(())
/// }
/// ```
///
/// With `RUST_BACKTRACE=1`, a backtrace follows the report.
pub fn set_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let backtrace = Backtrace::capture();
        let captured = backtrace.status() == BacktraceStatus::Captured;
        let report = Report::new(Panic::new(info, captured));
        // Not `eprintln!`, which panics when stderr cannot be written to, and a
        // panic in the hook aborts the process. There is nowhere left to report
        // the error, so it is ignored.
        let mut stderr = std::io::stderr().lock();
        let _ = writeln!(stderr, "{report:?}");
        if captured {
            // Apart from the report, which would wrap its long lines.
            let _ = writeln!(stderr, "Backtrace:\n{backtrace}");
        }
    }));
}

/// Where a panic happened.
#[derive(Debug)]
struct Panic {
    thread: String,
    location: String,
    message: Message,
    has_backtrace: bool,
}

/// What a panic said. It is the cause of [`Panic`].
#[derive(Debug)]
struct Message(String);

impl Panic {
    fn new(info: &PanicHookInfo<'_>, has_backtrace: bool) -> Self {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|message| (*message).to_owned())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "the panic has no message".into());
        Self {
            thread: std::thread::current().name().unwrap_or("<unnamed>").into(),
            location: info.location().map(ToString::to_string).unwrap_or_default(),
            message: Message(message),
            has_backtrace,
        }
    }
}

impl fmt::Display for Panic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let thread = crate::identifier(&self.thread);
        write!(f, "thread {thread} panicked")?;
        if !self.location.is_empty() {
            write!(f, " at {}", crate::path(&self.location))?;
        }
        Ok(())
    }
}

impl std::error::Error for Panic {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.message)
    }
}

impl Diagnostic for Panic {
    fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        (!self.has_backtrace).then(|| {
            let variable = crate::code("RUST_BACKTRACE=1");
            Box::new(format!("set {variable} to show a backtrace")) as _
        })
    }
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Message {}
