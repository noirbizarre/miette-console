<h1 align="center">miette-console</h1>

<p align="center"><strong>Miette diagnostics, styled with console-rs</strong></p>

<p align="center">
  <a href="https://github.com/noirbizarre/miette-console/actions/workflows/ci.yaml">
    <img src="https://github.com/noirbizarre/miette-console/actions/workflows/ci.yaml/badge.svg" alt="CI">
  </a>
  <a href="https://codecov.io/gh/noirbizarre/miette-console">
    <img src="https://codecov.io/gh/noirbizarre/miette-console/graph/badge.svg" alt="Codecov">
  </a>
  <a href="https://crates.io/crates/miette-console">
    <img src="https://img.shields.io/crates/v/miette-console" alt="crates.io">
  </a>
  <img src="https://img.shields.io/github/v/release/noirbizarre/miette-console" alt="Release">
  <img src="https://img.shields.io/github/license/noirbizarre/miette-console" alt="License">
</p>

---

Applications that style their terminal output with [`console`](https://docs.rs/console)
can use `miette-console` to render their [`miette`](https://docs.rs/miette) diagnostics
with the same styling library.

Reports have the layout of miette's `fancy` feature: source snippets with labels, causes, related diagnostics, help and
links. Existing errors and `#[derive(Diagnostic)]` stay as they are.

<p align="center">
  <a href="examples/semantic.rs">
    <img src="assets/semantic.png" width="700"
      alt="A colored report: an unknown overlay, its cause, the line of YAML that names it, and a help message">
  </a>
</p>

## Installation

```bash
cargo add miette-console
```

## Usage

Install the handler before the first error is created:

```rust
fn main() -> miette::Result<()> {
    miette_console::install()?;
    // The rest of the application.
    Ok(())
}
```

`ConsoleHandler::builder()` changes the settings, for example from command-line options:

```rust
use miette_console::ConsoleHandler;

fn main() -> miette::Result<()> {
    ConsoleHandler::builder()
        .context_lines(3)
        .footer("Report bugs at https://example.com/issues")
        .build()
        .install()?;
    Ok(())
}
```

## Customization

A `Theme` gives a `console::Style` to each part of a report. Messages can also say what their parts are, so that commands,
keys or paths look the same everywhere:

```rust
use console::Style;
use miette::Diagnostic;
use miette_console::{ConsoleHandler, Role, Theme, command, key};
use thiserror::Error;

#[derive(Debug, Diagnostic, Error)]
#[error("{} is not set", key(.0))]
#[diagnostic(help("run {}", command("app init")))]
struct Missing(String);

fn main() -> miette::Result<()> {
    ConsoleHandler::builder()
        .theme(
            Theme::default()
                .error(Style::new().red().bold())
                .role(Role::Command, Style::new().magenta().italic()),
        )
        .build()
        .install()?;
    Ok(())
}
```

Without colors, and outside of reports, these parts are between backticks: `` `user.name` is not set ``. Text from
elsewhere never gets a role by itself, even if it has backticks.

Two traits cover the rest, without changing the layout:

- `Formatter` styles all the text that has no role, whether it comes from the application or from elsewhere.
  `Backticks` is a ready-made one, which leaves a line as written when its backticks may belong to the text.
- `Highlighter` styles source code. The `syntect` feature has one, `SyntectHighlighter`, for the languages
  that `syntect` includes. TOML is not one of them.

The [`semantic` example](examples/semantic.rs) adapts an application's own message type and adds a role:

```bash
cargo run --example semantic
```

## Colors

[`console-colors`](https://docs.rs/console-colors) decides whether reports are colored, from stderr. The first matching
rule wins, and an empty variable counts as unset:

1. `Builder::color`, for reports only.
2. The `--color` or `--no-color` choice that the application records.
3. [`NO_COLOR`](https://no-color.org/) turns colors off.
4. [`FORCE_COLOR`](https://force-color.org/) turns them on, even when the output is redirected. `0` and `false` turn
   them off.
5. `CLICOLOR_FORCE`, unless it is `0`, turns them on.
6. `CLICOLOR=0` turns them off.
7. Otherwise, reports are colored in a terminal that supports colors.

The [`console-colors` rules](https://github.com/noirbizarre/console-colors#precedence) have the details, such as which
`TERM` values have no color.

For `--color` and `--no-color` options, add `console-colors` to the application and record the choice, so that reports and
every library that uses `console-colors` follow it. The application must use `console-colors` 0.3, as this crate does:
Cargo builds another minor version separately, and reports ignore the choice recorded there.

With `clap`, the `clap` feature provides both options, and `parse` records the choice:

```bash
cargo add console-colors@0.3 --features clap
```

```rust,ignore
#[derive(clap::Parser)]
struct Cli {
    #[command(flatten)]
    color: console_colors::ColorArgs,
}

let cli: Cli = console_colors::parse();
```

Without `clap`, run `cargo add console-colors@0.3` and record the choice at the start of the application:

```rust
use console_colors::{ColorChoice, set_color_choice};

// The user gave `--no-color`.
set_color_choice(ColorChoice::Never);
```

`console::set_colors_enabled_stderr` has no effect on reports.

`NO_GRAPHICS=1` replaces the drawings with sentences.

## Drawings

Reports are drawn with Unicode or ASCII characters, selected as with `fancy`:

| stderr | Unicode drawings |
|---|---|
| Redirected to a file or a pipe | Always |
| A terminal on Linux or macOS | When the locale ends with `UTF-8` or `UTF8`, except in the Linux text console |
| A terminal on Windows | In Windows Terminal, VS Code, Cmder, Alacritty, with `TERM=xterm-256color`, or when `CI` is set |

The locale is the first of `LC_ALL`, `LC_CTYPE` and `LANG` that is set. `Builder::unicode` overrides the detection.

## Migrating from `fancy`

1. Remove the feature, but keep the default ones, which include the derive macro:

   ```diff
   -miette = { version = "7", features = ["fancy"] }
   +miette = "7"
   ```

2. Run `cargo add miette-console`, then install the handler at the start of `main`, as shown in [Usage](#usage).
   Without it, `miette` prints errors in its debug format.

3. Replace what `fancy` provided:

| With `fancy` | With `miette-console` |
|---|---|
| `miette::MietteHandlerOpts` | `ConsoleHandler::builder()` |
| `terminal_links`, `with_cause_chain`, `show_related_errors_as_nested` | `links`, `causes`, `nest_related` |
| `force_narrated(true)` | `narrated(true)` |
| `miette::GraphicalTheme` | `Theme`, for the styles |
| `miette::highlighters::Highlighter` | `Highlighter` |
| `miette::set_panic_hook()` | `miette_console::set_panic_hook()` |
| the `syntect-highlighter` feature | the `syntect` feature and `.highlighter(SyntectHighlighter::default())` |

Some things are different on purpose:

- Terminal sequences in messages and labels are removed. Use [roles](#customization) to style parts of a message. In
  source code, a visible character replaces each control character, and the rest of the sequence stays.
- Without drawings, as with `NO_GRAPHICS=1`, causes that are diagnostics keep their code, help, URL and source code,
  which `miette` leaves out.
- Lines break at spaces and hyphens only, and source code never wraps.
- Drawing characters are either Unicode or ASCII. They cannot be customized one by one.
- Backtraces of panics come from the standard library, so they have more frames.

If another dependency enables `fancy`, `owo-colors` is still compiled, but reports use the installed handler.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Apache License 2.0 — see [LICENSE](LICENSE).

The report layout is adapted from miette, under the same license — see [NOTICE](NOTICE).
