//! Parts of a message that say what they are.
//!
//! A report handler only gets the text of a diagnostic, through `Display`. To
//! find the marked parts in it, they write a reference to themselves while a
//! report is being rendered on the same thread. References hold a random token
//! that is new for every report, so text from elsewhere cannot imitate one.

use std::cell::RefCell;
use std::fmt;
use std::hash::{BuildHasher, Hasher, RandomState};

/// What a part of a message is. [`Theme::role`](crate::Theme::role) gives it a style.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Role {
    /// A command to run, such as `git status`.
    Command,
    /// A configuration key.
    Key,
    /// A file or a directory.
    Path,
    /// The name of something else, such as a package or a user.
    Identifier,
    /// Anything else that is quoted literally.
    Code,
    /// A role of the application.
    Custom(&'static str),
}

/// Text with a [`Role`], to use inside the messages of a diagnostic.
///
/// Reports show it in the style of its role. Anywhere else, including logs and
/// reports without colors, it is the text between backticks.
///
/// ```
/// use miette::Diagnostic;
/// use miette_console::{command, key};
/// use thiserror::Error;
///
/// #[derive(Debug, Diagnostic, Error)]
/// #[error("{} is not set", key(.0))]
/// #[diagnostic(help("run {}", command("app init")))]
/// struct Missing(String);
///
/// assert_eq!(Missing("user.name".into()).to_string(), "`user.name` is not set");
/// ```
///
/// `thiserror` gives the names of fields to variables: if one is called `key`,
/// write `miette_console::key(.key)`.
///
/// The role is only known when the message is written for the report: it is lost
/// if the message is turned into a `String` before, but the backticks remain.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Marked {
    role: Role,
    text: String,
}

impl Marked {
    /// Give `value` a role.
    pub fn new(role: Role, value: impl fmt::Display) -> Self {
        // Plain, so that marked text inside `value` does not leave a reference.
        let text = in_scope(None, || value.to_string());
        Self { role, text }
    }
}

/// A command to run. See [`Marked`].
pub fn command(value: impl fmt::Display) -> Marked {
    Marked::new(Role::Command, value)
}

/// A configuration key. See [`Marked`].
pub fn key(value: impl fmt::Display) -> Marked {
    Marked::new(Role::Key, value)
}

/// A file or a directory. See [`Marked`].
///
/// ```
/// # use std::path::Path;
/// assert_eq!(miette_console::path(Path::new("a/b").display()).to_string(), "`a/b`");
/// ```
pub fn path(value: impl fmt::Display) -> Marked {
    Marked::new(Role::Path, value)
}

/// The name of something. See [`Marked`].
pub fn identifier(value: impl fmt::Display) -> Marked {
    Marked::new(Role::Identifier, value)
}

/// A literal quote. See [`Marked`].
pub fn code(value: impl fmt::Display) -> Marked {
    Marked::new(Role::Code, value)
}

impl fmt::Display for Marked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reference = SCOPES
            .try_with(|scopes| {
                scopes
                    .borrow_mut()
                    .last_mut()?
                    .as_mut()
                    .map(|s| s.add(self))
            })
            // The thread is ending: no report is being rendered.
            .unwrap_or_default();
        match reference {
            Some(reference) => f.write_str(&reference),
            None => write!(f, "{}", quoted(&self.text)),
        }
    }
}

/// How marked text looks without a style.
pub(crate) fn quoted(text: &str) -> String {
    format!("`{text}`")
}

/// The marked text written during one report.
struct Scope {
    token: String,
    marks: Vec<Marked>,
}

impl Scope {
    fn new() -> Self {
        // The standard library's only source of randomness.
        let random = || RandomState::new().build_hasher().finish();
        Self {
            token: format!("{:016x}{:016x}", random(), random()),
            marks: Vec::new(),
        }
    }

    fn add(&mut self, mark: &Marked) -> String {
        self.marks.push(mark.clone());
        format!("\u{2}{}:{}\u{3}", self.token, self.marks.len() - 1)
    }
}

thread_local! {
    /// The reports being rendered, innermost last: the message of an error may
    /// itself render a report. `None` turns references off.
    static SCOPES: RefCell<Vec<Option<Scope>>> = const { RefCell::new(Vec::new()) };
}

fn in_scope<T>(scope: Option<Scope>, run: impl FnOnce() -> T) -> T {
    /// Restores the previous scope even if a `Display` implementation panics.
    struct Leave;
    impl Drop for Leave {
        fn drop(&mut self) {
            let _ = SCOPES.try_with(|scopes| scopes.borrow_mut().pop());
        }
    }

    if SCOPES
        .try_with(|scopes| scopes.borrow_mut().push(scope))
        .is_err()
    {
        return run();
    }
    let _leave = Leave;
    run()
}

/// Render a report: marked text written by `run` can be found with [`split`].
pub(crate) fn rendering<T>(run: impl FnOnce() -> T) -> T {
    in_scope(Some(Scope::new()), run)
}

/// A part of a message.
#[derive(Debug, PartialEq)]
pub(crate) enum Part {
    /// Of unknown origin.
    Text(String),
    Marked(Role, String),
}

/// Find the marked text in a message.
pub(crate) fn split(message: &str) -> Vec<Part> {
    SCOPES
        .try_with(|scopes| match scopes.borrow().last() {
            Some(Some(scope)) => scope.split(message),
            _ => vec![Part::Text(message.to_owned())],
        })
        .unwrap_or_else(|_| vec![Part::Text(message.to_owned())])
}

impl Scope {
    fn split(&self, message: &str) -> Vec<Part> {
        let start = format!("\u{2}{}:", self.token);
        let mut parts = Vec::new();
        let mut rest = message;
        while let Some((before, after)) = rest.split_once(&start) {
            let reference = after.split_once('\u{3}').and_then(|(index, after)| {
                Some((self.marks.get(index.parse::<usize>().ok()?)?, after))
            });
            if !before.is_empty() {
                parts.push(Part::Text(before.to_owned()));
            }
            rest = match reference {
                Some((mark, after)) => {
                    parts.push(Part::Marked(mark.role, mark.text.clone()));
                    after
                }
                // Cut short by a precision, as in `{:.10}`: nothing to show.
                None => after.trim_start_matches(|c: char| c.is_ascii_digit()),
            };
        }
        if !rest.is_empty() {
            parts.push(Part::Text(rest.to_owned()));
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn marked_text_is_found_while_rendering() {
        rendering(|| {
            let message = format!("run {} now", command("app init"));
            assert_eq!(
                split(&message),
                [
                    Part::Text("run ".into()),
                    Part::Marked(Role::Command, "app init".into()),
                    Part::Text(" now".into()),
                ]
            );
        });
    }

    #[test]
    fn marked_text_is_quoted_after_rendering() {
        rendering(|| ());
        assert_eq!(command("app init").to_string(), "`app init`");
    }

    #[test]
    fn a_reference_from_another_report_is_only_text() {
        let old = rendering(|| command("rm").to_string());
        rendering(|| {
            let _ = command("other").to_string();
            assert_eq!(split(&old), [Part::Text(old.clone())]);
        });
    }

    #[test]
    fn a_panic_while_rendering_does_not_affect_later_text() {
        let _ = std::panic::catch_unwind(|| rendering(|| panic!("in a Display")));
        assert_eq!(key("a").to_string(), "`a`");
    }

    #[test]
    fn marked_text_inside_marked_text_is_quoted() {
        rendering(|| {
            let message = command(format_args!("edit {}", path("a"))).to_string();
            assert_eq!(
                split(&message),
                [Part::Marked(Role::Command, "edit `a`".into())]
            );
        });
    }
}
