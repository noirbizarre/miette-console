//! What a report looks like: its styles and its drawing characters.
//!
//! The default values are adapted from `miette`'s `GraphicalTheme` (Apache-2.0) and
//! modified, see `NOTICE`.

use console::Style;
use miette::Severity;

/// Styles of the parts of a report. The defaults are those of `miette`'s `fancy`.
#[derive(Clone, Debug)]
pub(crate) struct Theme {
    pub(crate) error: Style,
    pub(crate) warning: Style,
    pub(crate) advice: Style,
    pub(crate) help: Style,
    pub(crate) link: Style,
    pub(crate) line_number: Style,
    /// Used in turn, so that neighbouring labels are distinguishable.
    pub(crate) highlights: Vec<Style>,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            error: Style::new().red(),
            warning: Style::new().yellow(),
            advice: Style::new().cyan(),
            help: Style::new().cyan(),
            link: Style::new().cyan().underlined().bold(),
            line_number: Style::new().dim(),
            highlights: vec![
                Style::new().magenta().bold(),
                Style::new().yellow().bold(),
                Style::new().green().bold(),
            ],
        }
    }
}

impl Theme {
    pub(crate) fn severity(&self, severity: Severity) -> &Style {
        match severity {
            Severity::Error => &self.error,
            Severity::Warning => &self.warning,
            Severity::Advice => &self.advice,
        }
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
