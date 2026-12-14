// Lesson section 08: Choosing, non_exhaustive, and deep trees
// expect-error: E0004
//
// The README shows this rule with two crates (`shapes` and a crate that uses it). A snippet
// is a single crate, so this file shows the same error with a `#[non_exhaustive]` enum from
// another crate that is always available: `std::sync::atomic::Ordering` (5 variants today).
// Listing every current variant is not enough outside the defining crate:
//   error[E0004]: non-exhaustive patterns: `_` not covered
//   = note: `std::sync::atomic::Ordering` is marked as non-exhaustive, so a wildcard `_` is
//     necessary to match exhaustively
//
// The two-crate version from the README, built by hand with
//   rustc --crate-type lib --crate-name shapes shapes/src/lib.rs
//   rustc --extern shapes=libshapes.rlib src/main.rs
// gives the error quoted in the README (`&_` not covered, same note).
use std::sync::atomic::Ordering;

fn name(o: Ordering) -> &'static str {
    match o {
        Ordering::Relaxed => "Relaxed",
        Ordering::Release => "Release",
        Ordering::Acquire => "Acquire",
        Ordering::AcqRel => "AcqRel",
        Ordering::SeqCst => "SeqCst",
    }
}

fn main() {
    println!("{}", name(Ordering::SeqCst));
}
