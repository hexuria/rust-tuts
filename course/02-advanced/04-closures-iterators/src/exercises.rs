//! Exercises for the closures and iterators lesson (README section 9).
//!
//! Replace every `todo!()`, then run `cargo test -p advanced-04-closures-iterators`.
//! The reference solutions are in `src/solutions.rs`.

// The stubs leave parameters and fields unused until you fill them in.
#![allow(unused_variables, unused_mut, dead_code)]

/// Exercise 1 (Level 1): count the items for which `pred` returns true.
///
/// Choose the bound on `P` that accepts the most callers: it must work with `|&x| x > 6`,
/// with a closure that pushes every item it sees into a `Vec`, and with a plain `fn`.
/// The signature already has the answer (`FnMut`) so that the tests compile. Change it to
/// `Fn` and see which test stops compiling, then explain why `FnOnce` would not work either.
pub fn count_matches<T, P>(items: &[T], mut pred: P) -> usize
where
    P: FnMut(&T) -> bool,
{
    todo!()
}

/// Exercise 2 (Level 2): a counter factory.
///
/// Each call returns the current value and then increments it, starting at `start`.
/// Two counters must not share state.
pub fn make_counter(start: u32) -> impl FnMut() -> u32 {
    // Replace this closure with one that keeps its own state.
    move || todo!()
}

/// Exercise 2, second part: the first `n` values of a counter starting at `start`.
/// Use `std::iter::repeat_with` and `make_counter`, so `counted(5, 3)` is `[5, 6, 7]`.
pub fn counted(start: u32, n: usize) -> Vec<u32> {
    todo!()
}

/// Exercise 3 (Level 3): a Fibonacci iterator yielding 0, 1, 1, 2, 3, 5, ... as `u64`.
/// It must end instead of panicking on overflow.
pub struct Fib {
    curr: u64,
    next: u64,
}

/// A fresh Fibonacci iterator, starting at 0.
pub fn fib() -> Fib {
    todo!()
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        todo!()
    }
}

/// Exercise 3, second part: the sum of the even Fibonacci numbers below `limit`,
/// using adapters only (`even_fib_sum(4_000_000)` is 4,613,732).
pub fn even_fib_sum(limit: u64) -> u64 {
    todo!()
}

/// Exercise 4 (Level 4): your own adapter. `(0..10).every_nth(3)` yields 0, 3, 6, 9.
pub struct EveryNth<I> {
    inner: I,
    n: usize,
    first: bool,
}

impl<I: Iterator> Iterator for EveryNth<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        todo!()
    }
}

/// Exercise 4: the extension trait. `every_nth` must panic if `n` is 0.
pub trait MyIterExt: Iterator + Sized {
    fn every_nth(self, n: usize) -> EveryNth<Self> {
        todo!()
    }
}

impl<I: Iterator> MyIterExt for I {} // blanket impl: every iterator gets the method
