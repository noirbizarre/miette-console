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
//! [`MietteConsoleHandler::builder`] changes how reports look:
//!
//! - a [`Theme`] gives each part of a report a [`console::Style`];
//! - [`Marked`] text says what it is, such as a [`command`] or a [`path`], and
//!   gets the style that the theme has for this [`Role`];
//! - a [`Formatter`] styles the rest of the text;
//! - a [`Highlighter`] styles source code.
//!
//! None of them affects the layout.
//!
//! # Features
//!
//! - `syntect`: `SyntectHighlighter`, for the languages that `syntect` includes.

#![warn(missing_docs)]

mod color;
mod graphical;
mod handler;
mod highlight;
mod narrated;
mod panic;
mod prose;
mod semantic;
mod source;
#[cfg(feature = "syntect")]
mod syntect;
mod text;
mod theme;

pub use handler::{Builder, MietteConsoleHandler};
pub use highlight::{Highlighter, LineHighlighter};
use miette::InstallError;
pub use panic::set_panic_hook;
pub use prose::{Backticks, Element, Formatter, Span};
pub use semantic::{Marked, Role, code, command, identifier, key, path};
#[cfg(feature = "syntect")]
pub use syntect::SyntectHighlighter;
pub use theme::Theme;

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
