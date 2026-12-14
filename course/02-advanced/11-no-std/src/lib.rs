//! # no_std, core and alloc
//!
//! The lesson text is in `README.md` next to this crate.
//! Every runnable code block of the lesson is an example in `examples/`
//! (`cargo run -p advanced-11-no-std --example <name>`), and every block that is meant
//! to fail to compile is in `snippets/` with the error it must produce.
//!
//! Exercises: fill in `src/exercises.rs`, then run `cargo test -p advanced-11-no-std`.
//! Reference solutions are in `src/solutions.rs`; `cargo test -p advanced-11-no-std --features solutions`
//! runs the same tests against them.
//!
//! This library is `#![no_std]`: it only uses `core` and `alloc`. The `std`
//! feature links `std` back in and adds std-only API, without removing anything.

#![no_std]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

pub mod port;

#[cfg(not(feature = "solutions"))]
pub mod exercises;
#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
