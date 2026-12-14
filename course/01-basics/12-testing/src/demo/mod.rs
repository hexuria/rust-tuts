//! The code that the lesson's test sections show, with its unit tests and
//! doctests.
//!
//! Examples in `examples/` are binaries, and `cargo test` does not run the
//! `#[test]` functions of an example unless you ask for it by name. So every
//! test the README shows lives here, in the library, where
//! `cargo test -p basics-12-testing` runs it.

pub mod asserts;
pub mod docs;
pub mod fakes;
pub mod float;
pub mod money;
pub mod panics;

#[cfg(all(test, feature = "failing-demo"))]
mod failing;
