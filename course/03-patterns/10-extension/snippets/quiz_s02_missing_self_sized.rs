// Lesson section 02: Blanket extension traits over a trait (quiz)
// expect-error: E0277

pub struct EveryNth<I> {
    iter: I,
    n: usize,
}

pub trait IterExt: Iterator {
    fn every_nth(self, n: usize) -> EveryNth<Self> {
        EveryNth { iter: self, n }
    }
}

impl<I: Iterator + ?Sized> IterExt for I {}

fn main() {}
