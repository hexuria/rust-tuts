//! Exercises for "Traits and generics, all the way down" (section 9 of `README.md`).
//!
//! Replace every `todo!()` and run `cargo test -p advanced-02-traits-generics`.
//! Reference solutions: `src/solutions.rs`
//! (`cargo test -p advanced-02-traits-generics --features solutions`).

use std::marker::PhantomData;
use std::ops::{Add, AddAssign};

// ---------------------------------------------------------------------------
// Exercise 1: shapes with a default method
// ---------------------------------------------------------------------------

/// Exercise 1: a shape with two required methods and one provided method.
pub trait Shape {
    /// The area of the shape.
    fn area(&self) -> f64;
    /// A lowercase name such as `"circle"`.
    fn name(&self) -> String;
    /// Provided method: `"<name> with area <area>"`, with the area rounded to
    /// two decimals, so a unit circle gives `"circle with area 3.14"`.
    fn describe(&self) -> String {
        todo!()
    }
}

/// Exercise 1: a circle of radius `r`. Keep the default `describe`.
pub struct Circle {
    pub r: f64,
}

/// Exercise 1: a `w` by `h` rectangle. Override `describe` so that a 2 by 3
/// rectangle gives `"2x3 rect"`.
pub struct Rect {
    pub w: f64,
    pub h: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        todo!()
    }
    fn name(&self) -> String {
        todo!()
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        todo!()
    }
    fn name(&self) -> String {
        todo!()
    }
    fn describe(&self) -> String {
        todo!()
    }
}

/// Exercise 1: the sum of the areas of two shapes of possibly different types.
pub fn total_area<A: Shape, B: Shape>(a: &A, b: &B) -> f64 {
    let _ = (a, b);
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 2: vector arithmetic and a generic sum
// ---------------------------------------------------------------------------

/// Exercise 2: a 2D vector that supports `a + b` and `a += b`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        let _ = o;
        todo!()
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, o: Vec2) {
        let _ = o;
        todo!()
    }
}

/// Exercise 2: adds up any iterable of any type that can be added to itself
/// and has a zero (`Default`). Works for `vec![a, b, a]`, `[1, 2, 3]` and an
/// empty `Vec<Vec2>`.
pub fn sum_all<T, I>(items: I) -> T
where
    I: IntoIterator<Item = T>,
    T: Add<Output = T> + Default,
{
    let _ = items;
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 3: a type-state builder
// ---------------------------------------------------------------------------

/// Exercise 3: state marker, no URL set yet.
pub struct NoUrl;
/// Exercise 3: state marker, a URL has been set.
pub struct HasUrl;

/// Exercise 3: the finished request.
#[derive(Debug, PartialEq)]
pub struct Request {
    pub url: String,
    pub headers: Vec<(String, String)>,
}

/// Exercise 3: a builder whose state is part of its type.
///
/// `new()` starts in `NoUrl`, `url(..)` moves to `HasUrl`, `header(k, v)` works
/// in either state, and `build()` exists only in `HasUrl`, so calling it before
/// `url(..)` is a compile error (E0599). Replace the placeholder field with the
/// fields you need (keep a `PhantomData<State>`).
pub struct RequestBuilder<State> {
    _state: PhantomData<State>,
}

impl RequestBuilder<NoUrl> {
    /// Starts a builder with no URL and no headers.
    pub fn new() -> Self {
        todo!()
    }

    /// Sets the URL and moves to the `HasUrl` state, keeping the headers.
    pub fn url(self, url: &str) -> RequestBuilder<HasUrl> {
        let _ = url;
        todo!()
    }
}

impl Default for RequestBuilder<NoUrl> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S> RequestBuilder<S> {
    /// Appends a header, in either state.
    pub fn header(self, k: &str, v: &str) -> Self {
        let _ = (k, v);
        todo!()
    }
}

impl RequestBuilder<HasUrl> {
    /// Builds the request. Only available once a URL is set.
    pub fn build(self) -> Request {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 4: a const-generic fixed-capacity stack
// ---------------------------------------------------------------------------

/// Exercise 4: stores up to `N` items inline (no heap allocation) and works
/// for any `T`, not only `Copy` types. A `Stack<u8, 0>` rejects every push.
/// Replace the placeholder field with the fields you need.
pub struct Stack<T, const N: usize> {
    _todo: PhantomData<[T; N]>,
}

impl<T, const N: usize> Stack<T, N> {
    /// The capacity, `N`.
    pub const CAPACITY: usize = N;

    /// An empty stack.
    pub fn new() -> Self {
        todo!()
    }

    /// Pushes `value`, or gives it back in `Err` when the stack is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        let _ = value;
        todo!()
    }

    /// Removes and returns the top item.
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    /// The top item, without removing it.
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }

    /// The number of items.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// `true` when there are no items.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// `true` when `len() == N`.
    pub fn is_full(&self) -> bool {
        todo!()
    }
}

impl<T, const N: usize> Default for Stack<T, N> {
    fn default() -> Self {
        Self::new()
    }
}
