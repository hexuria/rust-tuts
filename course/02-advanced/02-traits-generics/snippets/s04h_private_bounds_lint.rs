// Lesson section 4: Default methods, supertraits and sealed traits
// expect-warning: trait `Sealed` is more private than the item `Format`
// Pitfall: a `pub(crate)` sealing trait triggers the `private_bounds` lint.

mod private {
    pub(crate) trait Sealed {}
}

pub trait Format: private::Sealed {
    fn ext(&self) -> &'static str;
}
