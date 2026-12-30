//! An application with its own vocabulary: configuration keys, commands and paths.
//!
//! It already describes its messages as typed spans, for other outputs than
//! diagnostics. Mapping them to roles is all that reports need.
//!
//! ```bash
//! cargo run --example semantic
//! ```

use std::fmt;

use console::Style;
use miette::{Diagnostic, NamedSource, Result, SourceSpan};
use miette_console::{Element, Formatter, Marked, MietteConsoleHandler, Role, Span, Theme};
use thiserror::Error;

/// The application's own message type.
#[derive(Clone, Debug)]
struct Rich(Vec<Part>);

#[derive(Clone, Debug)]
enum Part {
    Text(String),
    Key(String),
    Command(String),
    /// A role that `miette-console` does not know.
    Overlay(String),
}

const OVERLAY: Role = Role::Custom("overlay");

/// The adapter. Outside of a report, roles are shown with backticks.
impl fmt::Display for Rich {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for part in &self.0 {
            match part {
                Part::Text(text) => f.write_str(text)?,
                Part::Key(text) => Marked::new(Role::Key, text).fmt(f)?,
                Part::Command(text) => Marked::new(Role::Command, text).fmt(f)?,
                Part::Overlay(text) => Marked::new(OVERLAY, text).fmt(f)?,
            }
        }
        Ok(())
    }
}

/// Errors of other libraries often quote paths: show them like the others.
struct QuotedPaths;

impl Formatter for QuotedPaths {
    fn format(&self, text: &str, _: Element) -> Vec<Span> {
        // Every other piece is between quotes.
        let pieces: Vec<_> = text.split('\'').collect();
        if pieces.len() % 2 == 0 {
            return vec![Span::plain(text)];
        }
        pieces
            .iter()
            .enumerate()
            .map(|(index, piece)| match (index % 2, piece.starts_with('/')) {
                (0, _) => Span::plain(*piece),
                (_, true) => Span::role(Role::Path, *piece),
                (_, false) => Span::plain(format!("'{piece}'")),
            })
            .collect()
    }
}

#[derive(Debug, Diagnostic, Error)]
#[error("{message}")]
#[diagnostic(code(app::unknown_overlay), help("{help}"))]
struct UnknownOverlay {
    message: Rich,
    help: Rich,
    #[source_code]
    file: NamedSource<&'static str>,
    #[label("no such overlay")]
    span: SourceSpan,
    #[source]
    cause: std::io::Error,
}

fn load() -> Result<()> {
    let source = "name: laptop\nuses:\n  - apps/kity\n";
    Err(UnknownOverlay {
        message: Rich(vec![
            Part::Overlay("hosts/laptop".into()),
            Part::Text(" has an unknown overlay in ".into()),
            Part::Key("uses".into()),
        ]),
        help: Rich(vec![
            Part::Text("run ".into()),
            Part::Command("app list".into()),
            Part::Text(" to find the right name".into()),
        ]),
        file: NamedSource::new("hosts/laptop/overlay.yaml", source),
        span: (24, 9).into(),
        cause: std::io::Error::other("cannot open '/home/me/overlays/apps/kity': not found"),
    }
    .into())
}

fn main() -> Result<()> {
    MietteConsoleHandler::builder()
        .theme(
            Theme::default()
                .role(Role::Key, Style::new().white().bold())
                .role(Role::Command, Style::new().magenta().italic())
                .role(Role::Path, Style::new().blue())
                .role(OVERLAY, Style::new().cyan()),
        )
        .formatter(QuotedPaths)
        .build()
        .install()?;
    load()
}
