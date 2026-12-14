# Rust Tutorials

A three-part Rust course, from first bindings to idiomatic design patterns, where every code block is real code. Each lesson is a Cargo package: the lesson text is its `README.md`, every code sample that runs is an example you can `cargo run`, every sample that is meant to fail to compile is a snippet that the checker compiles to prove it fails with the stated error, and the graded exercises are functions you fill in and test with `cargo test`.

Everything is checked in CI on Rust 1.97.0, edition 2024.

**Free PDF books.** The course is also built into PDFs: one per lesson, one per part, and the complete book (about 1,450 pages), each lesson opening with a primer on the concepts behind it. Download them from the [Releases page](https://github.com/hexuria/rust-tuts/releases), get the newest build of `main` from the latest successful [CI run](https://github.com/hexuria/rust-tuts/actions/workflows/ci.yml) (artifact `rust-tuts-pdfs`), or build them yourself with `cargo xtask book`. See [book/README.md](book/README.md).

## Quick start

```sh
# 1. Install Rust with rustup (https://rustup.rs). The repo pins its toolchain in
#    rust-toolchain.toml, so rustup installs 1.97.0 with rustfmt and clippy on first use.
git clone https://github.com/hexuria/rust-tuts
cd rust-tuts

# 2. Read the first lesson, then run one of its examples
cargo run -p basics-01-variables --example s02_mut_reassign_and_push

# 3. Do its exercises in course/01-basics/01-variables/src/exercises.rs, then
cargo test -p basics-01-variables
```

## How a lesson works

```text
course/01-basics/01-variables/
├── primer.md          read first: the big picture, mental models, what the exercises assume
├── README.md          the lesson: explanations, quizzes (answers folded), exercises, cheat sheet
├── examples/          every runnable code block, named by section: cargo run -p <pkg> --example <name>
├── snippets/          every code block that must NOT compile, with the error it must produce
├── src/exercises.rs   the graded exercises: todo!() stubs for you to fill in
├── src/solutions.rs   reference solutions (no peeking until you try)
└── tests/             tests for the exercises: cargo test -p <pkg>
```

1. Read `primer.md` for the concepts behind the lesson, then the `README.md` top to bottom. Under each code block a ▶ line names the file behind it.
2. Run the examples as you go and change them. Try predicting the output first.
3. For a quiz, decide on your answer before opening **Answer**.
4. Do the exercises in `src/exercises.rs` and run `cargo test -p <pkg>` until it passes. Use the hints in the README. Compare with `src/solutions.rs` afterwards; `cargo test -p <pkg> --features solutions` runs the same tests against the reference solutions.
5. Read the cheat sheet at the end, then move to the next lesson.

Each part also has an overview page with a short version of every lesson (one idea, one sample, one quiz, one exercise). Use it as a map before the deep dives, or as a review afterwards.

## Learning path

Work through the parts in order: later lessons assume earlier ones.

### [Part 1: Rust Basics](course/01-basics/README.md)

Bindings, types, functions, control flow, ownership, borrowing, structs and enums, error handling, collections, a first look at traits and generics, modules and Cargo, testing and documentation.

| # | Lesson | Package |
|---|---|---|
| 1 | [Variables, mutability, shadowing and constants](course/01-basics/01-variables/README.md) | `basics-01-variables` |
| 2 | [Basic types, properly](course/01-basics/02-types/README.md) | `basics-02-types` |
| 3 | [Functions and expressions](course/01-basics/03-functions/README.md) | `basics-03-functions` |
| 4 | [Control flow, properly](course/01-basics/04-control-flow/README.md) | `basics-04-control-flow` |
| 5 | [Ownership, properly](course/01-basics/05-ownership/README.md) | `basics-05-ownership` |
| 6 | [Borrowing and references](course/01-basics/06-borrowing/README.md) | `basics-06-borrowing` |
| 7 | [Structs, enums and pattern matching](course/01-basics/07-structs-enums/README.md) | `basics-07-structs-enums` |
| 8 | [Option, Result and error handling](course/01-basics/08-errors/README.md) | `basics-08-errors` |
| 9 | [Collections: Vec, String and HashMap](course/01-basics/09-collections/README.md) | `basics-09-collections` |
| 10 | [Traits and generics, a first look](course/01-basics/10-traits-generics/README.md) | `basics-10-traits-generics` |
| 11 | [Modules, crates and Cargo](course/01-basics/11-modules-cargo/README.md) | `basics-11-modules-cargo` |
| 12 | [Testing and documentation](course/01-basics/12-testing/README.md) | `basics-12-testing` |

### [Part 2: Advanced Rust](course/02-advanced/README.md)

Lifetimes, traits and generics, trait objects, closures and iterators, smart pointers, concurrency, async with tokio, macros, unsafe and FFI, Cargo features and build scripts, no_std, memory layout and performance.

| # | Lesson | Package |
|---|---|---|
| 1 | [Lifetimes in depth](course/02-advanced/01-lifetimes/README.md) | `advanced-01-lifetimes` |
| 2 | [Traits and generics, all the way down](course/02-advanced/02-traits-generics/README.md) | `advanced-02-traits-generics` |
| 3 | [Trait objects and dynamic dispatch](course/02-advanced/03-trait-objects/README.md) | `advanced-03-trait-objects` |
| 4 | [Closures and iterators, from the inside](course/02-advanced/04-closures-iterators/README.md) | `advanced-04-closures-iterators` |
| 5 | [Smart pointers and interior mutability](course/02-advanced/05-smart-pointers/README.md) | `advanced-05-smart-pointers` |
| 6 | [Fearless concurrency](course/02-advanced/06-concurrency/README.md) | `advanced-06-concurrency` |
| 7 | [Async Rust, from poll to production](course/02-advanced/07-async/README.md) | `advanced-07-async` |
| 8 | [Macros: from macro_rules to derive](course/02-advanced/08-macros/README.md) | `advanced-08-macros` |
| 9 | [Unsafe Rust and FFI](course/02-advanced/09-unsafe-ffi/README.md) | `advanced-09-unsafe-ffi` |
| 10 | [Cargo features, cfg and build scripts](course/02-advanced/10-cargo-features/README.md) | `advanced-10-cargo-features` |
| 11 | [no_std, core and alloc](course/02-advanced/11-no-std/README.md) | `advanced-11-no-std` |
| 12 | [Memory layout and performance](course/02-advanced/12-performance/README.md) | `advanced-12-performance` |

### [Part 3: Rust Design Patterns](course/03-patterns/README.md)

Newtype, builder, typestate, RAII, strategy, state machines, command, observer, visitor, extension and sealed traits, error handling, arenas and index-based graphs, actors.

| # | Lesson | Package |
|---|---|---|
| 1 | [Newtype](course/03-patterns/01-newtype/README.md) | `patterns-01-newtype` |
| 2 | [Builder](course/03-patterns/02-builder/README.md) | `patterns-02-builder` |
| 3 | [Typestate](course/03-patterns/03-typestate/README.md) | `patterns-03-typestate` |
| 4 | [RAII and guards](course/03-patterns/04-raii/README.md) | `patterns-04-raii` |
| 5 | [Strategy: traits, closures and enums](course/03-patterns/05-strategy/README.md) | `patterns-05-strategy` |
| 6 | [State machines](course/03-patterns/06-state/README.md) | `patterns-06-state` |
| 7 | [Command and undo](course/03-patterns/07-command/README.md) | `patterns-07-command` |
| 8 | [Observer: callbacks, Weak and channels](course/03-patterns/08-observer/README.md) | `patterns-08-observer` |
| 9 | [Visitor and enum dispatch](course/03-patterns/09-visitor/README.md) | `patterns-09-visitor` |
| 10 | [Extension and sealed traits](course/03-patterns/10-extension/README.md) | `patterns-10-extension` |
| 11 | [Error handling patterns](course/03-patterns/11-errors/README.md) | `patterns-11-errors` |
| 12 | [Arenas and index-based graphs](course/03-patterns/12-arena/README.md) | `patterns-12-arena` |
| 13 | [Actors and message passing](course/03-patterns/13-actors/README.md) | `patterns-13-actors` |

## Commands

| What | Command |
|---|---|
| List all lesson packages | `cargo xtask list` |
| Run an example | `cargo run -p <pkg> --example <name>` |
| Check your exercise answers | `cargo test -p <pkg>` |
| Run the tests against the reference solutions | `cargo test -p <pkg> --features solutions` |
| Validate one lesson (examples, snippets, solutions) | `cargo xtask check course/<part>/<lesson>` |
| Validate the whole course (what CI runs) | `cargo xtask check` |
| See a snippet's real compiler error | `rustc --edition 2024 course/<part>/<lesson>/snippets/<name>.rs` |
| Build the PDF books (needs Typst 0.15) | `cargo xtask book` |
| Build one lesson's PDF | `cargo xtask book course/<part>/<lesson>` |

The async lesson uses tokio 1.54 and the macros lesson uses syn 2 and quote; everything else uses only the standard library. The Cargo features lesson has its own extra features and a `build.rs`, and the no_std lesson's library is itself `#![no_std]`. The unsafe/FFI lesson has two C interop demos in `course/02-advanced/09-unsafe-ffi/c/` (`sh course/02-advanced/09-unsafe-ffi/c/run.sh`, needs a C compiler).

## How the course is validated

`cargo xtask check` (source in [`xtask/`](xtask/src/main.rs)) does, for every lesson package:

- builds the package, its examples and tests with the reference solutions;
- runs every example and checks it exits cleanly, or panics or exits with the code it declares, and compares its stdout with the `// expect-stdout:` block when it has one;
- compiles every snippet with rustc and checks it fails with the declared error code (or warns with the declared text);
- runs the package's tests against the reference solutions;
- checks that every Rust block in the lesson's `primer.md` is identical to the example or snippet its ▶ line names.

CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) also checks that the exercise stubs compile, runs clippy with warnings denied on the lesson libraries and tests, runs the C interop demos, and builds the PDF books.

To set up a machine or an AI agent to validate (and improve) the course, follow [SETUP.md](SETUP.md). To add or change a lesson, see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

The lesson text, primers and PDF books are licensed under [CC BY 4.0](LICENSE-CC-BY-4.0): share and adapt them freely, with credit. The code is dual licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. See [LICENSE.md](LICENSE.md) for what each covers and how to give credit.
