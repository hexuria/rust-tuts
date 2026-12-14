# Setting up an environment to validate the course

This guide sets up a fresh machine, container or AI agent workspace (for example a Devin session) so it can build, run and validate every lesson in this repo, and then review and improve the tutorials. Section 5 has a prompt you can hand to an agent as is.

## 1. What the machine needs

- Linux or macOS, x86_64 or arm64.
- `git`, `curl`, and a C toolchain (`cc`, `ar`, a linker). Rust needs a linker for every example; the unsafe/FFI lesson also compiles two small C files.
  - Debian/Ubuntu: `sudo apt-get update && sudo apt-get install -y build-essential git curl`
  - macOS: `xcode-select --install`
- Network access to `static.rust-lang.org` (toolchain), `index.crates.io` and `static.crates.io` (tokio, syn, quote, proc-macro2). For the link check in step 4 it also needs `doc.rust-lang.org`, `docs.rs` and the other sites the lessons link to.
- About 3 GB of free disk for the toolchain and a full build.

## 2. Install Rust and fetch the repo

```sh
# rustup, without a default toolchain: the repo pins its own
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
. "$HOME/.cargo/env"

git clone https://github.com/hexuria/rust-tuts
cd rust-tuts

# Installs the toolchain from rust-toolchain.toml: Rust 1.97.0 with rustfmt and clippy
rustup toolchain install
rustc --version     # rustc 1.97.0
cargo xtask list    # prints the 40 lesson packages
```

For an agent platform with a "machine setup" or "repo setup" step, put the commands of sections 1 and 2 there, and add `cargo fetch` so dependencies are cached before the session starts.

## 3. Validate everything (what CI runs)

Run from the repo root. Each command must succeed.

```sh
# Every example runs as declared, every snippet fails with its declared error,
# every package's tests pass against the reference solutions.
cargo xtask check                       # ends with "N checks passed, 0 failed"

# The exercise stubs compile (a learner's first `cargo test` must build, then fail on todo!()).
cargo test --workspace --no-run

# Lesson libraries, solutions and tests are clippy-clean.
cargo clippy --workspace --lib --tests --all-features -- -D warnings

# The C interop demos of the unsafe/FFI lesson.
sh course/02-advanced/09-unsafe-ffi/c/run.sh
```

One lesson at a time: `cargo xtask check course/02-advanced/07-async`. A full check takes a few minutes on a laptop.

What the checker reads (details in [`xtask/src/main.rs`](xtask/src/main.rs)):

| File | Header | Meaning |
|---|---|---|
| `examples/*.rs` | none | must exit with status 0 |
| | `// expect: panic` | must panic |
| | `// expect: exit-code 1` | must exit with that status (for `main` returning `Err`) |
| | `// expect: no-run` | build only (programs that block forever or deadlock on purpose) |
| | `// expect-stdout:` then `// line` comments | stdout must match exactly (trailing spaces ignored) |
| `snippets/*.rs` | `// expect-error: E0382` | rustc must fail with that code |
| | `// expect-error` | rustc must fail (errors that have no code) |
| | `// expect-warning: <text>` | must compile with a warning containing the text |

## 4. Validate beyond the automated checks

The checker proves that the code does what its headers say. These checks need judgment or network access, so run them by hand or give them to an agent:

1. **Exercises fail before they are solved.** For a few packages, `cargo test -p <pkg>` (no features) must compile and fail only on `todo!()` panics; `cargo test -p <pkg> --features solutions` must pass.
2. **Text matches code.** In each lesson README, every code block has a ▶ line naming its example or snippet. Compare the block with the file, and compare the README's claims (printed values, quoted compiler errors, quiz answers) with what the file really does. `rustc --edition 2024 <snippet>` shows the full compiler message.
3. **External links.** These were not checked when the course was built, because the build environment could not reach the documentation sites. Check every `http` link in `README.md` files:
   ```sh
   grep -rhoE 'https?://[^) >"]+' --include=README.md course | sort -u | while read -r u; do
     printf '%s %s\n' "$(curl -sL -o /dev/null -w '%{http_code}' "$u")" "$u"
   done | grep -v '^200'
   ```
4. **Facts that depend on versions.** Claims like "stable since 1.xx", crate versions (tokio 1.54, syn 2 while syn 3 exists) and lint defaults should match the pinned toolchain and current crate releases.
5. **Things the checker cannot see.**
   - Snippets with a bare `// expect-error` only prove that compilation fails, not which error.
   - `compile_fail` doctests (macros, typestate, extension, newtype, modules and testing lessons) prove failure, but stable rustdoc does not check their error codes.
   - Errors from lints that only run in a full build (`unconditional_panic`, `arithmetic_overflow`) are checked by a test in `course/01-basics/02-types/tests/`, not by snippets.
   - Examples marked `no-run` (deliberate deadlocks and hangs) are only built.
   - Timing numbers in prose (concurrency, async, command lessons) vary by machine.
   - Implementation details of Rust 1.97 on 64-bit x86_64 are pinned in some expected output: Vec growth steps and type sizes (collections and performance lessons, opaque error sizes in the error handling patterns lesson). A new toolchain may change them; the text says they are not guaranteed.
   - Checked by hand, not by the checker: the bare-metal `#![no_std]` binary in the no_std lesson (built on Linux; `cargo build --target thumbv7em-none-eabihf` was not run), the `unexpected_cfgs` warning text in the Cargo features lesson (plain rustc does not run check-cfg), the bounds-check claims in the performance lesson (from `rustc -O --emit asm`), the `cargo test` filter behaviour described in the testing lesson, E0761 and the Cargo facts (profile defaults, Cargo.lock guidance, resolver 3) in the modules lesson, and the thiserror, anyhow, petgraph, slotmap, typed-arena and bumpalo facts quoted from their docs (those crates are not dependencies).
   - `examples/s04_exclusive_features.rs` in the Cargo features lesson calls `compile_error!` on purpose when both TLS features are on, so building that package's examples with `--all-features` fails by design. None of the commands in section 3 build examples with `--all-features`.
   - Undefined-behaviour demos in the unsafe lesson are not run under Miri. To try: `rustup +nightly component add miri` and `cargo +nightly miri run -p advanced-09-unsafe-ffi --example <name>`.

## 5. Prompt for an agent (Devin or similar)

Paste this after the machine is set up as in sections 1 and 2:

```text
You are validating and improving the Rust course in this repository (github.com/hexuria/rust-tuts).
Read README.md, SETUP.md and CONTRIBUTING.md first.

1. Run every command in SETUP.md section 3 and report the result of each. If anything fails,
   find the cause and fix it in the lesson (code and README together), never by weakening a
   check or deleting a test.
2. Do SETUP.md section 4: check the external links and fix or remove dead ones; review each lesson
   README against its examples and snippets; check version-dependent facts against Rust 1.97.0
   and the current tokio, syn and quote releases. Fix the text wherever it is wrong, and quote
   compiler messages only from real rustc output.
3. Improve where it helps a learner: unclear explanations, a missing example for a claim made only
   in prose, a missing edge case in an exercise's tests. Keep each lesson's structure and file
   naming as CONTRIBUTING.md describes, and keep every README code block backed by an example,
   a snippet or a solution.
4. Run `cargo xtask check` again; it must end with 0 failed. Open a pull request with your changes,
   listing each factual correction (what the text said, what is true, how you verified it).
```

## 6. Troubleshooting

- `error: toolchain '1.97.0' is not installed`: run `rustup toolchain install` in the repo root.
- `linker 'cc' not found`: install the C toolchain from section 1.
- An example fails on a slow machine with a timing assertion: report it; timing asserts were loosened for CI but may still be tight on a heavily loaded host.
- Builds compete for the same `target/` directory when several processes run at once: give each its own `CARGO_TARGET_DIR`.
