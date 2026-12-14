//! Reference solutions for the closures and iterators exercises (lesson section 9).
//!
//! Same public API as `src/exercises.rs`; the tests in `tests/exercises.rs` run against both.

/// Exercise 1: count the items for which `pred` returns true.
///
/// `FnMut` is the weakest bound that allows repeated calls: it accepts `Fn` closures,
/// closures that mutate their captures, and function items.
pub fn count_matches<T, P>(items: &[T], mut pred: P) -> usize
where
    P: FnMut(&T) -> bool,
{
    let mut n = 0;
    for item in items {
        if pred(item) {
            n += 1;
        }
    }
    n
}

/// Exercise 2: each call returns the current value, then increments it.
pub fn make_counter(start: u32) -> impl FnMut() -> u32 {
    let mut next = start;
    move || {
        let current = next;
        next += 1;
        current
    }
}

/// Exercise 2, second part: the first `n` values of a counter starting at `start`,
/// built with `std::iter::repeat_with`.
pub fn counted(start: u32, n: usize) -> Vec<u32> {
    std::iter::repeat_with(make_counter(start))
        .take(n)
        .collect()
}

/// Exercise 3: the Fibonacci numbers 0, 1, 1, 2, 3, 5, ... as `u64`,
/// ending (instead of overflowing) when the next value does not fit.
pub struct Fib {
    curr: u64,
    next: u64,
}

pub fn fib() -> Fib {
    Fib { curr: 0, next: 1 }
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let out = self.curr;
        let new_next = self.curr.checked_add(self.next)?; // end instead of overflowing
        self.curr = self.next;
        self.next = new_next;
        Some(out)
    }
}

/// Exercise 3, second part: the sum of the even Fibonacci numbers below `limit`,
/// with adapters only.
pub fn even_fib_sum(limit: u64) -> u64 {
    fib()
        .take_while(|&n| n < limit)
        .filter(|n| n % 2 == 0)
        .sum()
}

/// Exercise 4: yields the first item, then every `n`th item after it.
pub struct EveryNth<I> {
    inner: I,
    n: usize,
    first: bool,
}

impl<I: Iterator> Iterator for EveryNth<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        if self.first {
            self.first = false;
            self.inner.next()
        } else {
            self.inner.nth(self.n - 1) // skip n - 1, return the next
        }
    }
}

/// Exercise 4: an extension trait that adds `every_nth` to every iterator.
pub trait MyIterExt: Iterator + Sized {
    /// Panics if `n` is 0.
    fn every_nth(self, n: usize) -> EveryNth<Self> {
        assert!(n > 0, "n must be at least 1");
        EveryNth {
            inner: self,
            n,
            first: true,
        }
    }
}

impl<I: Iterator> MyIterExt for I {} // blanket impl: every iterator gets the method
