//! What a report looks like: its styles and its drawing characters.
//!
//! The default values are adapted from `miette`'s `GraphicalTheme` (Apache-2.0) and
//! modified, see `NOTICE`.

use console::Style;
use miette::Severity;

use crate::Role;

/// Styles of the parts of a report.
///
/// The defaults are those of `miette`'s `fancy`. Only styles can be changed, so
/// a theme cannot break the layout.
///
/// ```
/// use console::Style;
/// use miette_console::{MietteConsoleHandler, Role, Theme};
///
/// let theme = Theme::default()
///     .error(Style::new().red().bold())
///     .role(Role::Command, Style::new().magenta().italic());
/// let handler = MietteConsoleHandler::builder().theme(theme).build();
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Theme {
    error: Style,
    warning: Style,
    advice: Style,
    pub(crate) message: Style,
    code: Option<Style>,
    cause: Option<Style>,
    pub(crate) cause_text: Style,
    pub(crate) related: Style,
    pub(crate) help: Style,
    pub(crate) help_text: Style,
    pub(crate) footer: Style,
    pub(crate) link: Style,
    pub(crate) source_name: Style,
    pub(crate) line_number: Style,
    highlights: Vec<Style>,
    /// The last one wins.
    roles: Vec<(Role, Style)>,
}

impl Default for Theme {
    fn default() -> Self {
        let link = Style::new().cyan().underlined().bold();
        Self {
            highlights: vec![
                Style::new().magenta().bold(),
                Style::new().yellow().bold(),
                Style::new().green().bold(),
            ],
            roles: vec![
                (Role::Command, Style::new().cyan()),
                (Role::Key, Style::new().bold()),
                (Role::Path, Style::new().blue()),
                (Role::Identifier, Style::new().bold()),
                (Role::Code, Style::new().cyan()),
            ],
            error: Style::new().red(),
            warning: Style::new().yellow(),
            advice: Style::new().cyan(),
            help: Style::new().cyan(),
            source_name: link.clone(),
            link,
            line_number: Style::new().dim(),
            ..Self::plain()
        }
    }
}

/// Setters that only differ by the part they change.
macro_rules! setters {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        $(
            $(#[$doc])*
            pub fn $name(mut self, style: Style) -> Self {
                self.$name = style.into();
                self
            }
        )*
    };
}

impl Theme {
    /// A theme without any style, to start from nothing.
    pub fn plain() -> Self {
        let none = Style::new();
        Self {
            error: none.clone(),
            warning: none.clone(),
            advice: none.clone(),
            message: none.clone(),
            code: None,
            cause: None,
            cause_text: none.clone(),
            related: none.clone(),
            help: none.clone(),
            help_text: none.clone(),
            footer: none.clone(),
            link: none.clone(),
            source_name: none.clone(),
            line_number: none,
            highlights: Vec::new(),
            roles: Vec::new(),
        }
    }

    setters! {
        /// The code and the drawings of errors.
        error,
        /// The code and the drawings of warnings.
        warning,
        /// The code and the drawings of advice.
        advice,
        /// The message of a diagnostic.
        message,
        /// The code, instead of the style of the severity.
        code,
        /// The branches that lead to causes, instead of the style of the severity.
        cause,
        /// The message of a cause.
        cause_text,
        /// The word that starts a related diagnostic, such as `Error:`.
        related,
        /// The word `help:`.
        help,
        /// The help itself.
        help_text,
        /// The footer.
        footer,
        /// Links and URLs.
        link,
        /// The name of the source code, with the position.
        source_name,
        /// Line numbers.
        line_number,
    }

    /// Labels and their underlines. Neighbors get different styles, in turn.
    pub fn labels(mut self, styles: impl IntoIterator<Item = Style>) -> Self {
        self.highlights = styles.into_iter().collect();
        self
    }

    /// Text with a role. See [`Marked`](crate::Marked).
    ///
    /// Without a style, a role is shown with backticks.
    pub fn role(mut self, role: Role, style: Style) -> Self {
        self.roles.push((role, style));
        self
    }

    pub(crate) fn role_style(&self, role: Role) -> Option<&Style> {
        let found = self.roles.iter().rev().find(|(known, _)| *known == role);
        found
            .map(|(_, style)| style)
            .filter(|style| **style != Style::new())
    }

    pub(crate) fn severity(&self, severity: Severity) -> &Style {
        match severity {
            Severity::Error => &self.error,
            Severity::Warning => &self.warning,
            Severity::Advice => &self.advice,
        }
    }

    pub(crate) fn code_style(&self, severity: Severity) -> &Style {
        self.code.as_ref().unwrap_or(self.severity(severity))
    }

    pub(crate) fn cause_style(&self, severity: Severity) -> &Style {
        self.cause.as_ref().unwrap_or(self.severity(severity))
    }

    pub(crate) fn highlight(&self, index: usize) -> Style {
        match self.highlights.len() {
            0 => Style::new(),
            count => self.highlights[index % count].clone(),
        }
    }
}

/// Drawing characters, each one column wide.
#[derive(Debug)]
pub(crate) struct Characters {
    pub(crate) horizontal: char,
    pub(crate) vertical: char,
    /// Replaces `vertical` on rows that hold annotations instead of source.
    pub(crate) annotation: char,
    pub(crate) arrow_up: char,
    pub(crate) arrow_right: char,
    pub(crate) top_left: char,
    pub(crate) bottom_left: char,
    pub(crate) branch_right: char,
    pub(crate) branch_left: char,
    pub(crate) underline: char,
    /// Where a label is attached to its underline.
    pub(crate) underline_label: char,
    pub(crate) error: char,
    pub(crate) warning: char,
    pub(crate) advice: char,
    /// Stands for a control character found in source code.
    pub(crate) control: char,
}

impl Characters {
    pub(crate) const UNICODE: Self = Self {
        horizontal: '─',
        vertical: '│',
        annotation: '·',
        arrow_up: '▲',
        arrow_right: '▶',
        top_left: '╭',
        bottom_left: '╰',
        branch_right: '├',
        branch_left: '┤',
        underline: '─',
        underline_label: '┬',
        error: '×',
        warning: '⚠',
        advice: '☞',
        control: '\u{fffd}',
    };

    pub(crate) const ASCII: Self = Self {
        horizontal: '-',
        vertical: '|',
        annotation: ':',
        arrow_up: '^',
        arrow_right: '>',
        top_left: ',',
        bottom_left: '`',
        branch_right: '|',
        branch_left: '|',
        underline: '^',
        underline_label: '|',
        error: 'x',
        warning: '!',
        advice: '>',
        control: '?',
    };

    pub(crate) fn severity(&self, severity: Severity) -> char {
        match severity {
            Severity::Error => self.error,
            Severity::Warning => self.warning,
            Severity::Advice => self.advice,
        }
    }
}
