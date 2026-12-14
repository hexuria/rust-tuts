//! # Cargo features, cfg and build scripts
//!
//! The lesson text is in `README.md` next to this crate.
//! Every runnable code block of the lesson is an example in `examples/`
//! (`cargo run -p advanced-10-cargo-features --example <name>`), and every block that is meant
//! to fail to compile is in `snippets/` with the error it must produce.
//!
//! Exercises: fill in `src/exercises.rs`, then run `cargo test -p advanced-10-cargo-features`.
//! Reference solutions are in `src/solutions.rs`; `cargo test -p advanced-10-cargo-features --features solutions`
//! runs the same tests against them.

#[cfg(not(feature = "solutions"))]
pub mod exercises;
#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;

/// The unit table that `build.rs` generates from `units.txt` (section 7).
pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/units.rs"));
}

/// This library's crate name as rustc sees it (section 7 quiz).
pub const CRATE_NAME: &str = env!("CARGO_CRATE_NAME");
