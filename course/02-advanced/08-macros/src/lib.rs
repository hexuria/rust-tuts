//! # Macros: from macro_rules to derive
//!
//! The lesson text is in `README.md` next to this crate.
//! Every runnable code block of the lesson is an example in `examples/`
//! (`cargo run -p advanced-08-macros --example <name>`), and every
//! `macro_rules!` block that is meant to fail to compile is in `snippets/`
//! with the error it must produce. The procedural macros live in the
//! `derive/` sub-crate (package `advanced-08-macros-derive`); their error
//! demos are the `compile_fail` doctests in [`compile_fail`].
//!
//! Exercises: fill in `src/exercises.rs`, then run `cargo test -p advanced-08-macros`.
//! Reference solutions are in `src/solutions.rs`; `cargo test -p advanced-08-macros --features solutions`
//! runs the same tests against them.

#[cfg(not(feature = "solutions"))]
pub mod exercises;
#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;

pub mod compile_fail;

// ---------------------------------------------------------------------------
// Section 5 ($crate): this crate plays the library crate `mylib` of the
// lesson. examples/s05_crate_paths.rs is the binary crate that uses it.
// ---------------------------------------------------------------------------

/// The function that the exported macros below call.
pub fn helper(x: i32) -> i32 {
    x * 10
}

#[doc(hidden)]
pub mod __private {
    pub fn secret() -> &'static str {
        "secret"
    }
}

/// `scaled!(e)` is `helper(e)`, reached through `$crate`, so it works in any
/// crate, under any name.
#[macro_export]
macro_rules! scaled {
    ($e:expr) => {
        $crate::helper($e)
    };
}

/// Reaches a `#[doc(hidden)]` helper module through `$crate`.
#[macro_export]
macro_rules! uses_private {
    () => {
        $crate::__private::secret()
    };
}

/// The broken version: a bare `helper` path is resolved in the caller's crate.
///
/// ```compile_fail,E0425
/// // error[E0425]: cannot find function `helper` in this scope
/// let _ = advanced_08_macros::scaled_bare!(4);
/// ```
#[macro_export]
macro_rules! scaled_bare {
    ($e:expr) => {
        helper($e)
    };
}
