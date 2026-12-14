// Lesson section 05: Sealed traits: pitfall, a crate-private supertrait
// expect-warning: trait `Sealed` is more private than the item `Format`
// Compiled as a library (no `main`), like the README's src/lib.rs.

pub(crate) trait Sealed {}

pub trait Format: Sealed {}
