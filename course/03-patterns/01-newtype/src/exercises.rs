//! Exercises for the Newtype lesson (README section 9).
//!
//! Replace each `todo!()` with your solution, then run
//! `cargo test -p patterns-01-newtype`.
//! The reference solutions are in `src/solutions.rs`
//! (`cargo test -p patterns-01-newtype --features solutions`).
//!
//! The types and signatures are given so the tests can call them. Each
//! exercise lives in its own module, which is also its privacy boundary.

#![allow(unused_variables, dead_code, unused_imports)]
// The stubs below would trip these lints until they are filled in.
#![allow(clippy::non_canonical_clone_impl, clippy::non_canonical_partial_ord_impl)]

// ---------------------------------------------------------------------------
// Exercise 1 [Level 1]: temperatures that cannot be mixed
// ---------------------------------------------------------------------------

/// `Celsius(f64)` and `Fahrenheit(f64)` with `From` in both directions
/// (F = C × 9/5 + 32) and `is_freezing(t: Celsius)`. Calling `is_freezing`
/// with a `Fahrenheit` must need an explicit `.into()`.
pub mod temperature {
    /// A temperature in degrees Celsius.
    #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
    pub struct Celsius(pub f64);

    /// A temperature in degrees Fahrenheit.
    #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
    pub struct Fahrenheit(pub f64);

    /// F = C × 9/5 + 32.
    impl From<Celsius> for Fahrenheit {
        fn from(c: Celsius) -> Self {
            todo!("Exercise 1: convert Celsius to Fahrenheit")
        }
    }

    /// C = (F − 32) × 5/9.
    impl From<Fahrenheit> for Celsius {
        fn from(f: Fahrenheit) -> Self {
            todo!("Exercise 1: convert Fahrenheit to Celsius")
        }
    }

    /// True at or below 0 °C.
    pub fn is_freezing(t: Celsius) -> bool {
        todo!("Exercise 1: is_freezing")
    }
}

// ---------------------------------------------------------------------------
// Exercise 2 [Level 2]: a validated slug used as a map key
// ---------------------------------------------------------------------------

/// A `Slug` is 1 to 40 bytes, only `a-z`, `0-9` and `-`, not starting or
/// ending with `-`, and with no `--`. Provide `FromStr`, `TryFrom<&str>`,
/// `Display`, `AsRef<str>` and `Borrow<str>` so that a `HashMap<Slug, u32>`
/// can be queried with a `&str`. Code outside this module must not be able to
/// build an invalid `Slug`.
pub mod slug {
    use std::borrow::Borrow;
    use std::fmt;
    use std::str::FromStr;

    /// Keep the field private: outside this module, `parse` and `try_from`
    /// are the only ways to get a `Slug`.
    ///
    /// ```compile_fail,E0603
    /// use patterns_01_newtype::exercises::slug::Slug;
    /// let forged = Slug(String::from("NOT A SLUG")); // private constructor
    /// ```
    #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
    pub struct Slug(String);

    /// Why a string is not a valid slug. Check in this order: length, then
    /// characters (report the first bad one), then dashes.
    #[derive(Debug, PartialEq)]
    pub enum SlugError {
        Length,
        BadChar(char),
        Dashes,
    }

    impl FromStr for Slug {
        type Err = SlugError;
        fn from_str(s: &str) -> Result<Self, SlugError> {
            todo!("Exercise 2: validate and build a Slug")
        }
    }

    impl TryFrom<&str> for Slug {
        type Error = SlugError;
        fn try_from(s: &str) -> Result<Self, SlugError> {
            todo!("Exercise 2: delegate to FromStr")
        }
    }

    impl fmt::Display for Slug {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            todo!("Exercise 2: Display")
        }
    }

    impl AsRef<str> for Slug {
        fn as_ref(&self) -> &str {
            todo!("Exercise 2: AsRef<str>")
        }
    }

    impl Borrow<str> for Slug {
        fn borrow(&self) -> &str {
            todo!("Exercise 2: Borrow<str>")
        }
    }
}

// ---------------------------------------------------------------------------
// Exercise 3 [Level 3]: a typed repository with phantom IDs
// ---------------------------------------------------------------------------

/// `Id<T>` with a `PhantomData<fn() -> T>` marker and hand-written `Clone`,
/// `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord` impls with no bounds
/// on `T`, and a `Store<T>` backed by a `BTreeMap<Id<T>, T>` with `insert`,
/// `get`, `remove` and `ids()` (ascending). `Id<Book>` must be `Copy`, `Send`
/// and a `BTreeMap` key even when `Book` holds an `Rc` and implements nothing.
pub mod store {
    use std::cmp::Ordering;
    use std::collections::BTreeMap;
    use std::hash::{Hash, Hasher};
    use std::marker::PhantomData;

    /// An ID for rows of type `T`.
    pub struct Id<T> {
        raw: u64,
        _p: PhantomData<fn() -> T>,
    }

    impl<T> Id<T> {
        fn new(raw: u64) -> Self {
            todo!("Exercise 3: Id::new")
        }

        /// The raw number behind the ID.
        pub fn get(self) -> u64 {
            todo!("Exercise 3: Id::get")
        }
    }

    // The impl headers are written for you, without `T: Trait` bounds (that is
    // the point: `derive` would add them). Fill in the bodies.
    impl<T> Clone for Id<T> {
        fn clone(&self) -> Self {
            todo!("Exercise 3: Clone (hint: the type is Copy)")
        }
    }
    impl<T> Copy for Id<T> {}
    impl<T> PartialEq for Id<T> {
        fn eq(&self, o: &Self) -> bool {
            todo!("Exercise 3: compare the raw values")
        }
    }
    impl<T> Eq for Id<T> {}
    impl<T> Hash for Id<T> {
        fn hash<H: Hasher>(&self, h: &mut H) {
            todo!("Exercise 3: hash the raw value")
        }
    }
    impl<T> PartialOrd for Id<T> {
        fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
            todo!("Exercise 3: Some(self.cmp(o))")
        }
    }
    impl<T> Ord for Id<T> {
        fn cmp(&self, o: &Self) -> Ordering {
            todo!("Exercise 3: order by the raw values")
        }
    }

    /// Rows of type `T`, keyed by `Id<T>`. IDs start at 1 and are never reused.
    pub struct Store<T> {
        rows: BTreeMap<Id<T>, T>,
        next: u64,
    }

    impl<T> Store<T> {
        pub fn new() -> Self {
            todo!("Exercise 3: Store::new")
        }

        /// Stores `row` and returns its new ID.
        pub fn insert(&mut self, row: T) -> Id<T> {
            todo!("Exercise 3: Store::insert")
        }

        pub fn get(&self, id: Id<T>) -> Option<&T> {
            todo!("Exercise 3: Store::get")
        }

        pub fn remove(&mut self, id: Id<T>) -> Option<T> {
            todo!("Exercise 3: Store::remove")
        }

        /// The IDs currently stored, in ascending order.
        pub fn ids(&self) -> Vec<Id<T>> {
            todo!("Exercise 3: Store::ids")
        }
    }

    // Hand-written: `#[derive(Default)]` would require `T: Default`.
    impl<T> Default for Store<T> {
        fn default() -> Self {
            todo!("Exercise 3: same as Store::new")
        }
    }
}

// ---------------------------------------------------------------------------
// Exercise 4 [Level 4]: NonEmptyVec without Deref
// ---------------------------------------------------------------------------

/// `NonEmptyVec<T>` whose invariant (at least one element) cannot be broken
/// from outside this module, and which does not implement `Deref`.
pub mod non_empty {
    /// A vector that always holds at least one element. Do not add `Deref`:
    ///
    /// ```compile_fail,E0599
    /// use patterns_01_newtype::exercises::non_empty::NonEmptyVec;
    /// let mut v = NonEmptyVec::new(1);
    /// v.clear(); // no method named `clear`
    /// ```
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct NonEmptyVec<T>(Vec<T>); // invariant: len() >= 1

    impl<T> NonEmptyVec<T> {
        pub fn new(first: T) -> Self {
            todo!("Exercise 4: new")
        }

        pub fn push(&mut self, x: T) {
            todo!("Exercise 4: push")
        }

        /// Removes and returns the last element, but never the only one:
        /// returns `None` when one element is left.
        pub fn pop(&mut self) -> Option<T> {
            todo!("Exercise 4: pop")
        }

        /// Infallible: the vector is never empty.
        pub fn first(&self) -> &T {
            todo!("Exercise 4: first")
        }

        /// Infallible: the vector is never empty.
        pub fn last(&self) -> &T {
            todo!("Exercise 4: last")
        }

        #[allow(clippy::len_without_is_empty)]
        pub fn len(&self) -> usize {
            todo!("Exercise 4: len")
        }

        pub fn as_slice(&self) -> &[T] {
            todo!("Exercise 4: as_slice")
        }

        pub fn iter(&self) -> std::slice::Iter<'_, T> {
            todo!("Exercise 4: iter")
        }

        pub fn into_vec(self) -> Vec<T> {
            todo!("Exercise 4: into_vec")
        }
    }

    impl<T: Ord> NonEmptyVec<T> {
        /// The largest element, as `&T` (not `Option`).
        pub fn max(&self) -> &T {
            todo!("Exercise 4: max")
        }
    }

    impl<T> TryFrom<Vec<T>> for NonEmptyVec<T> {
        /// On failure, hand the (empty) input vector back.
        type Error = Vec<T>;
        fn try_from(v: Vec<T>) -> Result<Self, Vec<T>> {
            todo!("Exercise 4: TryFrom<Vec<T>>")
        }
    }

    impl<T> IntoIterator for NonEmptyVec<T> {
        type Item = T;
        type IntoIter = std::vec::IntoIter<T>;
        fn into_iter(self) -> Self::IntoIter {
            todo!("Exercise 4: IntoIterator by value")
        }
    }

    impl<'a, T> IntoIterator for &'a NonEmptyVec<T> {
        type Item = &'a T;
        type IntoIter = std::slice::Iter<'a, T>;
        fn into_iter(self) -> Self::IntoIter {
            todo!("Exercise 4: IntoIterator by reference")
        }
    }
}
