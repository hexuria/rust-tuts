// Lesson section 6: The Iterator trait and laziness
// A simplified copy of the std trait (a new trait that only reuses the name).

pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // plus many provided methods: map, filter, fold, collect, ...
}

fn main() {}
