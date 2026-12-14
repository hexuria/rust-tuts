// Lesson section 2: Trait bounds and where clauses
// expect-error: E0277

use std::hash::Hash;

struct Set<T: Hash + Eq> {
    items: Vec<T>,
}

impl<T> Set<T> {
    fn len(&self) -> usize {
        self.items.len()
    }
}

fn main() {}
