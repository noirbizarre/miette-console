//! Render [`miette`] diagnostics with [`console`] styles.
//!
//! [`install`] is all an application needs. Its errors and their derives stay as
//! they are:
//!
//! ```
//! fn main() -> miette::Result<()> {
//!     miette_console::install()?;
//!     // The rest of the application.
//!     Ok(())
//! }
//! ```
//!
//! [`MietteConsoleHandler::builder`] changes how reports look.

#![warn(missing_docs)]

mod color;
mod graphical;
mod handler;
mod narrated;
mod source;
mod text;
mod theme;

pub use handler::{Builder, MietteConsoleHandler};
use miette::InstallError;

/// Use a [`MietteConsoleHandler`] with the default settings for every report.
///
/// # Errors
///
/// Fails if a hook is already installed, which also happens when a report was
/// created before.
pub fn install() -> Result<(), InstallError> {
    MietteConsoleHandler::new().install()
}

/// Compiles and runs the examples of the README.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
