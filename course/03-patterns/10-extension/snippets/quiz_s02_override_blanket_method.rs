// Lesson section 02: Blanket extension traits over a trait (quiz)
// expect-error: E0119

trait IterExt: Iterator {
    fn tally(self) -> usize
    where
        Self: Sized,
    {
        self.count()
    }
}

impl<I: Iterator + ?Sized> IterExt for I {}

struct Countdown(usize);

impl Iterator for Countdown {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

impl IterExt for Countdown {
    fn tally(self) -> usize {
        self.0
    }
}

fn main() {}
