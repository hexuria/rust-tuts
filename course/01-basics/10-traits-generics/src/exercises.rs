//! Exercises for lesson 10, Traits and generics, a first look.
//!
//! Replace each `todo!()` and run `cargo test -p basics-10-traits-generics`.
//! The reference solutions are in `src/solutions.rs`.

use std::fmt;

/// Exercise 1 (warm-up): a `Shape` trait with a default method.
///
/// `name` and `area` are required. Give `describe` a default body that
/// returns `"<name> with area <area>"` with the area to two decimals, for
/// example `"rectangle with area 12.00"`.
pub trait Shape {
    fn name(&self) -> String;
    fn area(&self) -> f64;

    fn describe(&self) -> String {
        todo!("exercise 1: default describe")
    }
}

/// A rectangle, `w` wide and `h` high.
pub struct Rect {
    pub w: f64,
    pub h: f64,
}

/// A circle of radius `r`.
pub struct Circle {
    pub r: f64,
}

/// A square with sides of length `side`.
pub struct Square {
    pub side: f64,
}

/// Name `"rectangle"`, area `w * h`. Keep the default `describe`.
impl Shape for Rect {
    fn name(&self) -> String {
        todo!("exercise 1: Rect::name")
    }
    fn area(&self) -> f64 {
        todo!("exercise 1: Rect::area")
    }
}

/// Name `"circle"`, area `PI * r * r` (`std::f64::consts::PI`). Keep the default `describe`.
impl Shape for Circle {
    fn name(&self) -> String {
        todo!("exercise 1: Circle::name")
    }
    fn area(&self) -> f64 {
        todo!("exercise 1: Circle::area")
    }
}

/// Name `"square"`, area `side * side`. Override `describe` to return
/// `"square of side <side>"`, for example `"square of side 2"`.
impl Shape for Square {
    fn name(&self) -> String {
        todo!("exercise 1: Square::name")
    }
    fn area(&self) -> f64 {
        todo!("exercise 1: Square::area")
    }
}

/// Exercise 2 (easy): an amount of money in cents.
///
/// Implement `Display` so that `Money { cents: 1234 }` prints `$12.34`,
/// `Money { cents: -5 }` prints `-$0.05` and `Money { cents: 0 }` prints
/// `$0.00`. It must not panic for any `i64`, including `i64::MIN`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    pub cents: i64,
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = f;
        todo!("exercise 2")
    }
}

/// Exercise 3 (medium): a pair of two values of the same type.
///
/// `new` and `swap` work for every `T`. `cmp_display` exists only when
/// `T: PartialOrd + Display` and returns `"largest member is x = 7"` when
/// `x >= y`, otherwise `"largest member is y = 9"`.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair<T> {
    pub x: T,
    pub y: T,
}

impl<T> Pair<T> {
    /// Build a pair.
    pub fn new(x: T, y: T) -> Self {
        let _ = (x, y);
        todo!("exercise 3: new")
    }

    /// Return the pair with `x` and `y` exchanged.
    pub fn swap(self) -> Pair<T> {
        todo!("exercise 3: swap")
    }
}

impl<T: PartialOrd + fmt::Display> Pair<T> {
    /// Name the larger member; `x` wins a tie.
    pub fn cmp_display(&self) -> String {
        todo!("exercise 3: cmp_display")
    }
}

/// Exercise 4 (medium-hard): the Collatz sequence as an iterator.
///
/// Start at `start`. From `n`, the next term is `n / 2` when `n` is even
/// and `3 * n + 1` when it is odd. The iterator yields `start`, every term
/// after it, and finally `1`, then returns `None`.
/// `Collatz::new(6)` yields 6, 3, 10, 5, 16, 8, 4, 2, 1.
/// `Collatz::new(0)` yields nothing. If the next term would overflow `u64`,
/// the iterator ends after the current term.
pub struct Collatz {
    next: Option<u64>,
}

impl Collatz {
    pub fn new(start: u64) -> Self {
        let _ = start;
        todo!("exercise 4: new")
    }
}

impl Iterator for Collatz {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let _ = self.next;
        todo!("exercise 4: next")
    }
}

/// Exercise 5 (hard): the first item with the largest key.
///
/// Call `key` on each item and return the item whose key is largest, or
/// `None` for an empty slice. On a tie, return the first such item.
/// `max_by_key(&["hi", "hello", "world"], |s| s.len())` is `Some(&"hello")`.
pub fn max_by_key<T, K, F>(items: &[T], key: F) -> Option<&T>
where
    K: Ord,
    F: Fn(&T) -> K,
{
    let _ = (items, key);
    todo!("exercise 5")
}
