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

> [!NOTE]
> This crate is at an early stage: diagnostic rendering is not implemented yet.

## Installation

```bash
cargo add miette-console
```

## Usage

```rust
miette_console::run()?;
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT — see [LICENSE](LICENSE).
