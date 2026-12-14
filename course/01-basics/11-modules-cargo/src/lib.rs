//! # Modules, crates and Cargo
//!
//! The lesson text is in `README.md` next to this crate.
//! Every runnable code block of the lesson is an example in `examples/`
//! (`cargo run -p basics-11-modules-cargo --example <name>`), and every block that is meant
//! to fail to compile is in `snippets/` with the error it must produce.
//!
//! Exercises: fill in `src/exercises.rs`, then run `cargo test -p basics-11-modules-cargo`.
//! Reference solutions are in `src/solutions.rs`; `cargo test -p basics-11-modules-cargo --features solutions`
//! runs the same tests against them.
//!
//! This library also holds a small multi-file module tree, `shop`, that the
//! examples of sections 1, 2 and 7 use:
//!
//! ```text
//! src/lib.rs            crate root: `pub mod shop;` and the re-exports below
//! src/shop.rs           module `shop`: `pub mod cart; mod pricing;`
//! src/shop/cart.rs      module `shop::cart`
//! src/shop/pricing.rs   module `shop::pricing` (private)
//! ```

pub mod shop;

// The public API in one place: users write `basics_11_modules_cargo::Cart`
// instead of `basics_11_modules_cargo::shop::cart::Cart`.
pub use shop::Money;
pub use shop::cart::Cart;

#[cfg(not(feature = "solutions"))]
pub mod exercises;
#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
