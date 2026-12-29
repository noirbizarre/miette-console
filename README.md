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

## Installation

```bash
cargo add miette-console
```

Then remove the `fancy` feature from `miette`, if it is enabled:

```toml
[dependencies]
miette = "7"
miette-console = "0.1"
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

`MietteConsoleHandler::builder()` changes the settings, for example from command-line options:

```rust
use miette_console::MietteConsoleHandler;

fn main() -> miette::Result<()> {
    MietteConsoleHandler::builder()
        .context_lines(3)
        .footer("Report bugs at https://example.com/issues")
        .build()
        .install()?;
    Ok(())
}
```

## Colors

Reports are colored when stderr is a terminal. Two environment variables change that, whatever their value, as long as
they are not empty:

| Variable | Effect |
|---|---|
| [`FORCE_COLOR`](https://force-color.org/) | Always color, even when the output is redirected |
| [`NO_COLOR`](https://no-color.org/) | Never color |

`FORCE_COLOR` wins when both are set, and `Builder::color` wins over both. Use it for a `--color` option.

`CLICOLOR_FORCE` is also supported, after these two. `NO_GRAPHICS=1` replaces the drawings with sentences.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Apache License 2.0 — see [LICENSE](LICENSE).

The report layout is adapted from miette, under the same license — see [NOTICE](NOTICE).
