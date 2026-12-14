// Lesson section 6: #![warn(missing_docs)] flags public items without a doc comment
// expect-warning: missing documentation for a function

#![warn(missing_docs)]
//! A tiny library crate.

/// Documented: no warning.
pub fn documented() {}

pub fn undocumented() {}
