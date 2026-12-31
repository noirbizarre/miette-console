# AGENTS.md

Notes for anyone — human or otherwise — changing this repository.

## What this project is

A `miette` report handler built on `console`. It replaces miette's `fancy` feature without changes to an application's
errors, and lets the application style reports without writing a handler. It owns the layout; `console` owns styles and
`console-colors` decides when reports are colored, and nothing here duplicates them.

## Non-negotiable invariants

Each of these should be enforced by a hook or a test. An invariant nothing
checks is a comment, and it will be violated.

1. **The default layout is that of `fancy`**, except for the differences listed at the top of `tests/parity.rs`, which
   enforces it. Add to that list only on purpose.
2. **Colors change nothing but escape sequences, except for marked text.** Layout works on spans, and only
   `text::write_lines` writes sequences. Enforced by `tests/parity.rs`. Marked text has backticks when its role has no
   style to show, so colors can also move its line breaks. Enforced by `tests/customization.rs`.
3. **Text from a diagnostic never reaches the terminal raw.** Enforced by `tests/robustness.rs`.
4. **Only the application can give a role to text.** Marked text is found with a random token, new for each report, never
   by its content. Enforced by `tests/customization.rs` and the tests of `semantic.rs`.
5. **`owo-colors` is not a dependency.** Enforced by `tests/dependencies.rs`. It still appears in the local
   `Cargo.lock` because tests compare with `fancy`.

## Layout

```text
src/
├── lib.rs        the library surface
├── handler.rs    the handler, its options, and what they default to
├── theme.rs      styles and drawing characters
├── semantic.rs   marked text, and how reports find it
├── prose.rs      from the text of a diagnostic to styled lines
├── highlight.rs  the traits for syntax highlighting
├── syntect.rs    their implementation behind the `syntect` feature
├── panic.rs      panics as reports
├── graphical.rs  the report with drawings
├── narrated.rs   the report in sentences
├── source.rs     reading source code around labels
└── text.rs       styled lines: wrapping, sanitizing, writing
```

There is no binary. Anything `pub` in `lib.rs` is public API, so keep the
surface small and deliberate.

## Style

**Every non-obvious line carries a comment saying why.** Not what — the code
says what. Ideally naming the failure it prevents. A comment that restates the
code is worse than none.

**Rendering does not fail.** It runs while an application is already reporting an error, so unreadable source code or
unusual text becomes part of the report instead of an error or a panic.

**Test names are sentences.** `an_unchanged_input_produces_no_output`, not
`test_run_2`. The name should say what would be broken if it failed.

## Commits

Conventional Commits, enforced by Commitizen with Emotional on `commit-msg`. The type becomes a
changelog heading, so choose it as if someone will read it in release notes —
because they will.

## Releases

Driven by gh-ship. Never bump a version or push a tag by hand: `cliff.toml`
derives the version from the commit history, `prepare-release` applies it, and
`.github/ship.yml` is the contract between them. See CONTRIBUTING.md.

## Before you push

Follow [CONTRIBUTING.md's validation guidance](CONTRIBUTING.md#before-you-push)
to choose checks relevant to the change and report any skipped checks in your
handoff or PR description.

## This repository is generated from a template

The toolchain, hooks, CI and release workflows come from
[rust.tpl](https://github.com/noirbizarre/rust.tpl). `mise tpl:update` fetches the
latest render and `mise tpl:merge` applies it. Files carrying template-owned content end with
project-specific section markers: add below them. Global mise tools instead go
between the begin/end project-specific tools markers inside `[tools]`.

Changing template-owned content here fixes it in one repository. Changing it in
the template fixes it in all of them — prefer that.
