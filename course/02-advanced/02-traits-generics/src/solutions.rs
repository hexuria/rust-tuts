//! Reference solutions for the exercises of "Traits and generics, all the way down".
//! Same public API as `exercises.rs`.

use std::marker::PhantomData;
use std::ops::{Add, AddAssign};

// Exercise 1

/// Exercise 1: a shape with two required methods and one provided method.
pub trait Shape {
    /// The area of the shape.
    fn area(&self) -> f64;
    /// A lowercase name such as `"circle"`.
    fn name(&self) -> String;
    /// Provided method: calls the required methods through `self`.
    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
    }
}

/// Exercise 1: a circle of radius `r`.
pub struct Circle {
    pub r: f64,
}

/// Exercise 1: a `w` by `h` rectangle.
pub struct Rect {
    pub w: f64,
    pub h: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
    fn name(&self) -> String {
        "circle".to_string()
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
    fn name(&self) -> String {
        "rect".to_string()
    }
    fn describe(&self) -> String {
        format!("{}x{} rect", self.w, self.h)
    }
}

/// Exercise 1: two type parameters, so the shapes may have different types.
pub fn total_area<A: Shape, B: Shape>(a: &A, b: &B) -> f64 {
    a.area() + b.area()
}

// Exercise 2

/// Exercise 2: a 2D vector that supports `a + b` and `a += b`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, o: Vec2) {
        *self = *self + o;
    }
}

/// Exercise 2: `Output = T` feeds each result back in; `Default` is the zero.
pub fn sum_all<T, I>(items: I) -> T
where
    I: IntoIterator<Item = T>,
    T: Add<Output = T> + Default,
{
    items.into_iter().fold(T::default(), |acc, x| acc + x)
}

// Exercise 3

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
pub struct RequestBuilder<State> {
    url: Option<String>,
    headers: Vec<(String, String)>,
    _state: PhantomData<State>,
}

impl RequestBuilder<NoUrl> {
    /// Starts a builder with no URL and no headers.
    pub fn new() -> Self {
        RequestBuilder {
            url: None,
            headers: Vec::new(),
            _state: PhantomData,
        }
    }

    /// Sets the URL and moves to the `HasUrl` state, keeping the headers.
    pub fn url(self, url: &str) -> RequestBuilder<HasUrl> {
        RequestBuilder {
            url: Some(url.to_string()),
            headers: self.headers,
            _state: PhantomData,
        }
    }
}

impl Default for RequestBuilder<NoUrl> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S> RequestBuilder<S> {
    /// Appends a header, in either state.
    pub fn header(mut self, k: &str, v: &str) -> Self {
        self.headers.push((k.to_string(), v.to_string()));
        self
    }
}

impl RequestBuilder<HasUrl> {
    /// Builds the request. Only available once a URL is set.
    pub fn build(self) -> Request {
        Request {
            url: self.url.expect("HasUrl guarantees a url"),
            headers: self.headers,
        }
    }
}

// Exercise 4

/// Exercise 4: `[Option<T>; N]` plus a length, inline, for any `T`.
pub struct Stack<T, const N: usize> {
    items: [Option<T>; N],
    len: usize,
}

impl<T, const N: usize> Stack<T, N> {
    /// The capacity, `N`.
    pub const CAPACITY: usize = N;

    /// An empty stack. The inline const block makes `None` once per element,
    /// so `T` does not have to be `Copy`.
    pub fn new() -> Self {
        Stack {
            items: [const { None }; N],
            len: 0,
        }
    }

    /// Pushes `value`, or gives it back in `Err` when the stack is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == N {
            return Err(value);
        }
        self.items[self.len] = Some(value);
        self.len += 1;
        Ok(())
    }

    /// Removes and returns the top item.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        self.items[self.len].take()
    }

    /// The top item, without removing it.
    pub fn peek(&self) -> Option<&T> {
        self.len.checked_sub(1).and_then(|i| self.items[i].as_ref())
    }

    /// The number of items.
    pub fn len(&self) -> usize {
        self.len
    }

    /// `true` when there are no items.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// `true` when `len() == N`.
    pub fn is_full(&self) -> bool {
        self.len == N
    }
}

impl<T, const N: usize> Default for Stack<T, N> {
    fn default() -> Self {
        Self::new()
    }
}
