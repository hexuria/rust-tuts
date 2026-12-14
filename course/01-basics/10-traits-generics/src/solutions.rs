//! Reference solutions for lesson 10, Traits and generics, a first look.
//!
//! Same API as `src/exercises.rs`. Run the tests against these with
//! `cargo test -p basics-10-traits-generics --features solutions`.

use std::fmt;

/// Exercise 1: a `Shape` trait with a default `describe` method.
pub trait Shape {
    fn name(&self) -> String;
    fn area(&self) -> f64;

    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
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

impl Shape for Rect {
    fn name(&self) -> String {
        String::from("rectangle")
    }
    fn area(&self) -> f64 {
        self.w * self.h
    }
}

impl Shape for Circle {
    fn name(&self) -> String {
        String::from("circle")
    }
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
}

impl Shape for Square {
    fn name(&self) -> String {
        String::from("square")
    }
    fn area(&self) -> f64 {
        self.side * self.side
    }
    fn describe(&self) -> String {
        format!("square of side {}", self.side)
    }
}

/// Exercise 2: an amount of money in cents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    pub cents: i64,
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        let abs = self.cents.unsigned_abs(); // no overflow, even for i64::MIN
        write!(f, "{sign}${}.{:02}", abs / 100, abs % 100)
    }
}

/// Exercise 3: a pair of two values of the same type.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair<T> {
    pub x: T,
    pub y: T,
}

impl<T> Pair<T> {
    pub fn new(x: T, y: T) -> Self {
        Pair { x, y }
    }

    pub fn swap(self) -> Pair<T> {
        Pair {
            x: self.y,
            y: self.x,
        }
    }
}

impl<T: PartialOrd + fmt::Display> Pair<T> {
    pub fn cmp_display(&self) -> String {
        if self.x >= self.y {
            format!("largest member is x = {}", self.x)
        } else {
            format!("largest member is y = {}", self.y)
        }
    }
}

/// Exercise 4: the Collatz sequence as an iterator.
pub struct Collatz {
    next: Option<u64>,
}

impl Collatz {
    pub fn new(start: u64) -> Self {
        Collatz {
            next: if start == 0 { None } else { Some(start) },
        }
    }
}

impl Iterator for Collatz {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let current = self.next?;
        self.next = if current == 1 {
            None
        } else if current % 2 == 0 {
            Some(current / 2)
        } else {
            current.checked_mul(3).and_then(|n| n.checked_add(1))
        };
        Some(current)
    }
}

/// Exercise 5: the first item with the largest key.
pub fn max_by_key<T, K, F>(items: &[T], key: F) -> Option<&T>
where
    K: Ord,
    F: Fn(&T) -> K,
{
    let mut best: Option<(&T, K)> = None;
    for item in items {
        let k = key(item);
        let better = match &best {
            None => true,
            Some((_, best_k)) => k > *best_k, // `>`, not `>=`: the first maximum stays
        };
        if better {
            best = Some((item, k));
        }
    }
    best.map(|(item, _)| item)
}
