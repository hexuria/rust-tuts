// Lesson section 02: Blanket extension traits over a trait

use std::collections::BTreeMap;

/// Adapter returned by `every_nth`, like std's Map or Filter.
pub struct EveryNth<I> {
    iter: I,
    n: usize,
    first: bool,
}

impl<I: Iterator> Iterator for EveryNth<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> {
        if self.first {
            self.first = false;
            self.iter.next()
        } else {
            self.iter.nth(self.n - 1)
        }
    }
}

pub trait IterExt: Iterator {
    fn every_nth(self, n: usize) -> EveryNth<Self>
    where
        Self: Sized,
    {
        assert!(n > 0, "every_nth(0) makes no sense");
        EveryNth { iter: self, n, first: true }
    }

    fn counts(self) -> BTreeMap<Self::Item, usize>
    where
        Self: Sized,
        Self::Item: Ord,
    {
        let mut map = BTreeMap::new();
        for item in self {
            *map.entry(item).or_insert(0) += 1;
        }
        map
    }

    // Takes &mut self, so it needs no Sized bound and works on dyn Iterator.
    fn next_two(&mut self) -> Option<(Self::Item, Self::Item)> {
        let a = self.next()?;
        let b = self.next()?;
        Some((a, b))
    }
}

impl<I: Iterator + ?Sized> IterExt for I {}

fn main() {
    let v: Vec<u32> = (1..=10).every_nth(3).collect();
    println!("{v:?}"); // [1, 4, 7, 10]

    let c = "mississippi".chars().counts();
    println!("{c:?}"); // {'i': 4, 'm': 1, 'p': 2, 's': 4}

    let mut boxed: Box<dyn Iterator<Item = u32>> = Box::new(5..9);
    println!("{:?}", boxed.next_two()); // Some((5, 6))
    let dynref: &mut dyn Iterator<Item = u32> = &mut boxed;
    println!("{:?}", dynref.next_two()); // Some((7, 8))
}

// expect-stdout:
// [1, 4, 7, 10]
// {'i': 4, 'm': 1, 'p': 2, 's': 4}
// Some((5, 6))
// Some((7, 8))
