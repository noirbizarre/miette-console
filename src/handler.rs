//! The report handler and its options.

use std::fmt;
use std::sync::Arc;

use console::Term;
use console_colors::{ColorChoice, Stream, detect_stream, detect_stream_with_choice};
use miette::{Diagnostic, InstallError, ReportHandler};

use crate::Theme;
use crate::graphical::Graphical;
use crate::narrated::Narrated;
use crate::prose::Prose;
use crate::text::{Wrap, write_lines};
use crate::theme::Characters;
use crate::{Formatter, Highlighter, semantic};

/// The width used when stderr is not a terminal.
const DEFAULT_WIDTH: usize = 80;

/// Renders [`miette`] diagnostics for terminals, with [`console`] styles.
///
/// Settings left alone follow stderr, where reports are usually written:
///
/// - Colors follow [`console_colors`]: the `--color` or `--no-color` choice that
///   the application records with [`console_colors::set_color_choice`], then
///   variables such as `NO_COLOR` and `FORCE_COLOR`, then the terminal.
///   [`console::set_colors_enabled_stderr`] has no effect on reports.
/// - Drawings are Unicode when stderr is redirected. In a terminal, they follow
///   the locale, or on Windows the terminal application, as in `miette`.
/// - Links and the width depend on the terminal.
///
/// The environment is read for each report, not when the handler is created.
///
/// ```
/// use miette::{Diagnostic, miette};
/// use miette_console::ConsoleHandler;
///
/// let handler = ConsoleHandler::builder()
///     .color(false)
///     .unicode(true)
///     .width(80)
///     .build();
/// let report = miette!(help = "check the path", "file not found");
/// assert_eq!(
///     handler.render(&*report),
///     "  × file not found\n  help: check the path\n",
/// );
/// ```
#[derive(Clone, Debug, Default)]
pub struct ConsoleHandler {
    options: Builder,
}

/// Options of a [`ConsoleHandler`], from [`ConsoleHandler::builder`].
#[derive(Clone, Debug)]
#[must_use = "call `build` to get a handler"]
pub struct Builder {
    theme: Theme,
    formatter: Option<Shared<dyn Formatter>>,
    highlighter: Option<Shared<dyn Highlighter>>,
    color: Option<bool>,
    unicode: Option<bool>,
    links: Option<bool>,
    narrated: Option<bool>,
    width: Option<usize>,
    context_lines: usize,
    tab_width: usize,
    causes: bool,
    nest_related: bool,
    wrap_lines: bool,
    break_words: bool,
    footer: Option<String>,
}

/// An extension of the application. The hook clones the handler for each error.
struct Shared<T: ?Sized>(Arc<T>);

impl<T: ?Sized> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

// Extensions do not have to implement `Debug` for the builder to have it.
impl<T: ?Sized> fmt::Debug for Shared<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(std::any::type_name::<T>())
    }
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            formatter: None,
            highlighter: None,
            color: None,
            unicode: None,
            links: None,
            narrated: None,
            width: None,
            context_lines: 1,
            tab_width: 4,
            causes: true,
            nest_related: false,
            wrap_lines: true,
            break_words: true,
            footer: None,
        }
    }
}

impl Builder {
    /// Use other styles.
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// Choose how the text of diagnostics looks.
    pub fn formatter(mut self, formatter: impl Formatter + 'static) -> Self {
        self.formatter = Some(Shared(Arc::new(formatter)));
        self
    }

    /// Highlight the syntax of source code. By default, it has no style.
    pub fn highlighter(mut self, highlighter: impl Highlighter + 'static) -> Self {
        self.highlighter = Some(Shared(Arc::new(highlighter)));
        self
    }

    /// Turn colors on or off for reports, whatever the terminal, the environment
    /// and the recorded choice say.
    ///
    /// For `--color` and `--no-color` options, prefer
    /// [`console_colors::set_color_choice`], which the rest of the application
    /// follows too.
    pub fn color(mut self, color: bool) -> Self {
        self.color = Some(color);
        self
    }

    /// Draw with Unicode characters, or with ASCII only.
    pub fn unicode(mut self, unicode: bool) -> Self {
        self.unicode = Some(unicode);
        self
    }

    /// Make error codes clickable, or show URLs as text.
    ///
    /// Links are terminal sequences too. By default they need both a terminal
    /// that supports them and colors.
    pub fn links(mut self, links: bool) -> Self {
        self.links = Some(links);
        self
    }

    /// Describe the diagnostic in sentences, without drawings or styles.
    ///
    /// By default, this is the case when `NO_GRAPHICS` is set to anything but `0`.
    pub fn narrated(mut self, narrated: bool) -> Self {
        self.narrated = Some(narrated);
        self
    }

    /// Wrap text to this many columns instead of the width of the terminal.
    pub fn width(mut self, width: usize) -> Self {
        self.width = Some(width);
        self
    }

    /// Lines of source code to show around each label. The default is 1.
    pub fn context_lines(mut self, lines: usize) -> Self {
        self.context_lines = lines;
        self
    }

    /// Columns between tab stops. The default is 4.
    pub fn tab_width(mut self, width: usize) -> Self {
        self.tab_width = width;
        self
    }

    /// Show the causes of the error. This is the default.
    pub fn causes(mut self, causes: bool) -> Self {
        self.causes = causes;
        self
    }

    /// Draw related diagnostics as branches instead of one after the other.
    pub fn nest_related(mut self, nest: bool) -> Self {
        self.nest_related = nest;
        self
    }

    /// Wrap long lines of text. This is the default. Source code never wraps.
    pub fn wrap_lines(mut self, wrap: bool) -> Self {
        self.wrap_lines = wrap;
        self
    }

    /// Split words that are longer than a line. This is the default.
    pub fn break_words(mut self, break_words: bool) -> Self {
        self.break_words = break_words;
        self
    }

    /// Text to show at the end of every report.
    pub fn footer(mut self, footer: impl Into<String>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// Finish.
    #[must_use]
    pub fn build(self) -> ConsoleHandler {
        ConsoleHandler { options: self }
    }

    fn is_narrated(&self) -> bool {
        self.narrated
            .unwrap_or_else(|| std::env::var_os("NO_GRAPHICS").is_some_and(|value| value != "0"))
    }
}

impl ConsoleHandler {
    /// A handler with the default settings.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Start from the default settings.
    pub fn builder() -> Builder {
        Builder::default()
    }

    /// Use this handler for every [`miette::Report`] of the process.
    ///
    /// # Errors
    ///
    /// Fails if a hook is already installed, which also happens when a report was
    /// created before.
    pub fn install(self) -> Result<(), InstallError> {
        miette::set_hook(Box::new(move |_| Box::new(self.clone())))
    }

    /// The report as text, which ends with a newline.
    #[must_use]
    pub fn render(&self, diagnostic: &dyn Diagnostic) -> String {
        let mut output = String::new();
        self.write(&mut output, diagnostic)
            .expect("writing to a string cannot fail");
        output
    }

    fn write(&self, f: &mut impl fmt::Write, diagnostic: &dyn Diagnostic) -> fmt::Result {
        semantic::rendering(|| self.write_report(f, diagnostic))
    }

    fn write_report(&self, f: &mut impl fmt::Write, diagnostic: &dyn Diagnostic) -> fmt::Result {
        let options = &self.options;
        let footer = options.footer.as_deref();
        let mut prose = Prose {
            theme: &options.theme,
            formatter: options.formatter.as_ref().map(|shared| &*shared.0),
            color: false,
            tab_width: options.tab_width,
        };
        if options.is_narrated() {
            let narrated = Narrated {
                context_lines: options.context_lines,
                prose,
                causes: options.causes,
            };
            return f.write_str(&narrated.report(diagnostic, footer));
        }
        let term = Term::stderr();
        // Even when the builder decides, go through detection: on Windows, it is
        // what lets the console interpret colors.
        let color = match options.color {
            Some(true) => detect_stream_with_choice(Stream::Stderr, ColorChoice::Always),
            Some(false) => detect_stream_with_choice(Stream::Stderr, ColorChoice::Never),
            // Not `Auto` above, which would replace the choice of the application.
            None => detect_stream(Stream::Stderr),
        }
        .has_color();
        prose.color = color;
        // Not `console`'s `wants_emoji`, which would draw ASCII where `fancy`
        // does not.
        let unicode = options
            .unicode
            .unwrap_or_else(|| supports_unicode::on(supports_unicode::Stream::Stderr));
        let graphical = Graphical {
            theme: &options.theme,
            prose,
            highlighter: options
                .highlighter
                .as_ref()
                .filter(|_| color)
                .map(|shared| &*shared.0),
            characters: if unicode {
                &Characters::UNICODE
            } else {
                &Characters::ASCII
            },
            wrap: Wrap {
                width: options.width.unwrap_or_else(|| {
                    term.size_checked()
                        .map_or(DEFAULT_WIDTH, |(_, columns)| columns.into())
                }),
                wrap_lines: options.wrap_lines,
                break_words: options.break_words,
            },
            links: options.links.unwrap_or_else(|| {
                color && supports_hyperlinks::on(supports_hyperlinks::Stream::Stderr)
            }),
            context_lines: options.context_lines,
            tab_width: options.tab_width,
            causes: options.causes,
            nest_related: options.nest_related,
        };
        write_lines(f, &graphical.report(diagnostic, footer), color)
    }
}

impl ReportHandler for ConsoleHandler {
    fn debug(&self, diagnostic: &dyn Diagnostic, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `{:#?}` asks for the structure of the error, as with miette's handlers.
        if f.alternate() {
            return fmt::Debug::fmt(diagnostic, f);
        }
        self.write(f, diagnostic)
    }
}
