// Lesson section 5: [None; N] copies the element, so Option<T> must be Copy
// expect-error: E0277
pub struct Slots<T, const N: usize> {
    items: [Option<T>; N],
}

impl<T, const N: usize> Slots<T, N> {
    pub fn new() -> Self {
        Slots { items: [None; N] }
    }

    pub fn capacity(&self) -> usize {
        self.items.len()
    }
}
