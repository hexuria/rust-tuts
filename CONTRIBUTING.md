# Contributing to the course

The rule that keeps this course honest: **every Rust code block in a lesson README is backed by a file the checker verifies.** If you change a block, change its file; if you add a block, add a file.

## Layout

```text
Cargo.toml                       workspace: members are course/*/[0-9]* plus the macros derive crate and xtask
rust-toolchain.toml              pins Rust 1.97.0 (edition 2024 everywhere)
xtask/                           the checker: cargo xtask check | list
course/<part>/README.md          the part overview page, backed by course/<part>/00-overview/
course/<part>/<NN-lesson>/       one Cargo package per lesson
    README.md                    lesson text
    Cargo.toml                   package <part>-<NN-lesson>, feature `solutions`
    src/lib.rs                   exposes `exercises` (stubs), or `solutions.rs` under the feature
    src/exercises.rs             todo!() stubs with the task in doc comments
    src/solutions.rs             reference solutions, same public API
    tests/exercises.rs           tests that pass on solutions and fail on stubs
    examples/                    runnable code blocks
    snippets/                    code blocks that must fail to compile (or warn)
```

Parts are `01-basics`, `02-advanced` and `03-patterns`; package names start with `basics-`, `advanced-` and `patterns-`.

## Backing a code block

- **Runs:** add `examples/sNN_<what>.rs` (`NN` is the README section number; quizzes are `sNN_quiz_<what>.rs` in most lessons). Start it with `// Lesson section N: <heading>`. If the README shows a fragment, the example may add the surrounding `fn main` or type definitions. Add an `// expect-stdout:` block when the output is deterministic, or `// expect: panic`, `// expect: exit-code N`, `// expect: no-run` as needed (see SETUP.md section 3). Under the README block, add `▶ Run: \`cargo run -p <pkg> --example <name>\``.
- **Must not compile:** add `snippets/sNN_<what>.rs` with `// expect-error: E0xxx` (or `// expect-warning: <text>`). Make it a complete program whose only error is the one being taught. Under the README block, add `▶ Must fail with E0xxx: [snippets/<name>.rs](snippets/<name>.rs)`. For a quiz, put the ▶ line inside the Answer `<details>` so it does not give the answer away.
- **Cannot be checked** (C code, TOML, shell, pseudo-code): use the right fence language. For a Rust fragment that truly cannot be completed, put `<!-- not checked: <reason> -->` on the line before the fence. Keep these rare.

Quote compiler messages only from real `rustc --edition 2024` output on the pinned toolchain.

## Exercises

Each deep dive has graded exercises. A stub in `src/exercises.rs` must compile and panic with `todo!()`; the tests in `tests/exercises.rs` must fail on the stubs and pass with `--features solutions`. Keep the README's hints, and keep its solution blocks identical to `src/solutions.rs`. Format `src/` and `tests/` with `rustfmt --edition 2024`; do not format `examples/` or `snippets/`, because they mirror the README text.

## Before you open a pull request

```sh
cargo xtask check course/<part>/<lesson>     # 0 failed
cargo test -p <pkg> --no-run                  # stubs compile
cargo clippy -p <pkg> --lib --tests --features solutions -- -D warnings
```

CI runs the same checks on the whole course. Write in plain, direct English.
