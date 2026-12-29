//! Whether a report is colored.
//!
//! `console` decides for the terminal, but it treats an empty `NO_COLOR` as set
//! and ignores `FORCE_COLOR`. Both standards are therefore applied here first:
//! <https://no-color.org/> and <https://force-color.org/>.

use std::ffi::OsString;

use console::Term;

/// Decide from the process environment and stderr.
pub(crate) fn enabled(explicit: Option<bool>) -> bool {
    decide(
        explicit,
        |name| std::env::var_os(name),
        console::colors_enabled_stderr,
        // `is_dumb` is console's own rule for terminals that cannot be styled.
        || Term::stderr().is_term() && !console::is_dumb(),
    )
}

/// The rules themselves, apart from global state so that each one is testable.
fn decide(
    explicit: Option<bool>,
    var: impl Fn(&str) -> Option<OsString>,
    console_default: impl FnOnce() -> bool,
    terminal_has_colors: impl FnOnce() -> bool,
) -> bool {
    let non_empty = |name| var(name).is_some_and(|value| !value.is_empty());

    if let Some(explicit) = explicit {
        return explicit;
    }
    // Before NO_COLOR, as in the reference code of force-color.org. The value is
    // irrelevant to both standards: `FORCE_COLOR=0` forces colors too.
    if non_empty("FORCE_COLOR") {
        return true;
    }
    if non_empty("NO_COLOR") {
        return false;
    }
    if var("CLICOLOR_FORCE").is_some_and(|value| value != "0") {
        return true;
    }
    // An empty NO_COLOR must have no effect, but console has already switched
    // colors off because of it, so its answer cannot be used.
    if var("NO_COLOR").is_some() {
        return terminal_has_colors() && var("CLICOLOR").is_none_or(|value| value != "0");
    }
    console_default()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    fn decide_with(explicit: Option<bool>, vars: &[(&str, &str)], terminal: bool) -> bool {
        decide(
            explicit,
            |name| {
                vars.iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| value.into())
            },
            // What console answers: any NO_COLOR, even an empty one, disables.
            || terminal && !vars.iter().any(|(key, _)| *key == "NO_COLOR"),
            || terminal,
        )
    }

    #[rstest]
    #[case::terminal(&[], true, true)]
    #[case::redirected(&[], false, false)]
    #[case::no_color(&[("NO_COLOR", "1")], true, false)]
    #[case::no_color_ignores_its_value(&[("NO_COLOR", "0")], true, false)]
    #[case::empty_no_color_is_unset(&[("NO_COLOR", "")], true, true)]
    #[case::empty_no_color_does_not_force(&[("NO_COLOR", "")], false, false)]
    #[case::empty_no_color_keeps_clicolor(&[("NO_COLOR", ""), ("CLICOLOR", "0")], true, false)]
    #[case::force_color(&[("FORCE_COLOR", "1")], false, true)]
    #[case::force_color_ignores_its_value(&[("FORCE_COLOR", "0")], false, true)]
    #[case::empty_force_color_is_unset(&[("FORCE_COLOR", "")], false, false)]
    #[case::force_color_beats_no_color(&[("FORCE_COLOR", "1"), ("NO_COLOR", "1")], false, true)]
    #[case::clicolor_force(&[("CLICOLOR_FORCE", "1")], false, true)]
    #[case::clicolor_force_zero_is_unset(&[("CLICOLOR_FORCE", "0")], false, false)]
    #[case::no_color_beats_clicolor_force(&[("CLICOLOR_FORCE", "1"), ("NO_COLOR", "1")], true, false)]
    fn the_environment_selects_colors(
        #[case] vars: &[(&str, &str)],
        #[case] terminal: bool,
        #[case] expected: bool,
    ) {
        assert_eq!(decide_with(None, vars, terminal), expected);
    }

    #[test]
    fn an_explicit_choice_beats_the_environment() {
        assert!(!decide_with(Some(false), &[("FORCE_COLOR", "1")], true));
        assert!(decide_with(Some(true), &[("NO_COLOR", "1")], false));
    }
}
