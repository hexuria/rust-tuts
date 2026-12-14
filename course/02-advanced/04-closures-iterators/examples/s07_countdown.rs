// Lesson section 7: Implementing your own iterators

use std::iter::FusedIterator;

/// Counts down from `from` to 1.
struct Countdown {
    from: u32,
    to: u32, // exclusive lower end, moved up by next_back
}

impl Countdown {
    fn new(from: u32) -> Self {
        Countdown { from, to: 0 }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.from > self.to {
            let v = self.from;
            self.from -= 1;
            Some(v)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = (self.from - self.to) as usize;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.from > self.to {
            self.to += 1;
            Some(self.to)
        } else {
            None
        }
    }
}

impl ExactSizeIterator for Countdown {}
impl FusedIterator for Countdown {}

fn main() {
    assert_eq!(Countdown::new(3).collect::<Vec<_>>(), [3, 2, 1]);
    assert_eq!(Countdown::new(3).rev().collect::<Vec<_>>(), [1, 2, 3]);

    let mut c = Countdown::new(4);
    assert_eq!(c.len(), 4);
    assert_eq!(c.next(), Some(4));
    assert_eq!(c.next_back(), Some(1));
    assert_eq!(c.len(), 2);

    let s: u32 = Countdown::new(10).filter(|n| n % 2 == 0).map(|n| n * n).sum();
    assert_eq!(s, 220);
}
