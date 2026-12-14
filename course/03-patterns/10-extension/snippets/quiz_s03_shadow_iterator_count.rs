// Lesson section 03: Method resolution and name conflicts: the future-std hazard (quiz)
// expect-error: E0034

trait MyIter: Iterator {
    fn count(self) -> usize
    where
        Self: Sized,
    {
        42
    }
}

impl<I: Iterator> MyIter for I {}

fn main() {
    println!("{}", [1, 2].iter().count());
}
