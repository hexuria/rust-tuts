//! # Trait objects and dynamic dispatch
//!
//! The lesson text is in `README.md` next to this crate.
//! Every runnable code block of the lesson is an example in `examples/`
//! (`cargo run -p advanced-03-trait-objects --example <name>`), and every block that is meant
//! to fail to compile is in `snippets/` with the error it must produce.
//!
//! Exercises: fill in `src/exercises.rs`, then run `cargo test -p advanced-03-trait-objects`.
//! Reference solutions are in `src/solutions.rs`; `cargo test -p advanced-03-trait-objects --features solutions`
//! runs the same tests against them.

#[cfg(not(feature = "solutions"))]
pub mod exercises;
#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
