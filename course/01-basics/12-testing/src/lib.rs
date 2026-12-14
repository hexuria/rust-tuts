//! # Testing and documentation
//!
//! The lesson text is in `README.md` next to this crate.
//! Every runnable code block of the lesson is an example in `examples/`
//! (`cargo run -p basics-12-testing --example <name>`), and every block that is meant
//! to fail to compile is in `snippets/` with the error it must produce.
//!
//! The test code the lesson shows lives in [`demo`] (unit tests and doctests)
//! and in `tests/demo_money.rs` (an integration test), so `cargo test` really
//! runs it.
//!
//! Exercises: fill in `src/exercises.rs`, then run `cargo test -p basics-12-testing`.
//! Reference solutions are in `src/solutions.rs`; `cargo test -p basics-12-testing --features solutions`
//! runs the same tests against them.

pub mod demo;

#[cfg(not(feature = "solutions"))]
pub mod exercises;
#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
