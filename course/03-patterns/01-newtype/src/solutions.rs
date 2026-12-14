//! Reference solutions for the Newtype exercises (lesson section 9).
//!
//! Same public API as `src/exercises.rs`. Run the tests against this file with
//! `cargo test -p patterns-01-newtype --features solutions`.

/// Exercise 1 [Level 1]: temperatures that cannot be mixed.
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
            Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
        }
    }

    /// C = (F − 32) × 5/9.
    impl From<Fahrenheit> for Celsius {
        fn from(f: Fahrenheit) -> Self {
            Celsius((f.0 - 32.0) * 5.0 / 9.0)
        }
    }

    /// True at or below 0 °C. A `Fahrenheit` needs an explicit `.into()`.
    pub fn is_freezing(t: Celsius) -> bool {
        t <= Celsius(0.0)
    }
}

/// Exercise 2 [Level 2]: a validated slug used as a map key.
pub mod slug {
    use std::borrow::Borrow;
    use std::fmt;
    use std::str::FromStr;

    /// 1 to 40 bytes of `a-z`, `0-9` and `-`, not starting or ending with `-`,
    /// and with no `--`. The field is private: code outside this module cannot
    /// build a `Slug` without going through `FromStr` / `TryFrom`.
    ///
    /// ```compile_fail,E0603
    /// use patterns_01_newtype::exercises::slug::Slug;
    /// let forged = Slug(String::from("NOT A SLUG")); // private constructor
    /// ```
    #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
    pub struct Slug(String);

    /// Why a string is not a valid slug. Checked in this order: length, then
    /// characters (reporting the first bad one), then dashes.
    #[derive(Debug, PartialEq)]
    pub enum SlugError {
        Length,
        BadChar(char),
        Dashes,
    }

    impl FromStr for Slug {
        type Err = SlugError;
        fn from_str(s: &str) -> Result<Self, SlugError> {
            if s.is_empty() || s.len() > 40 {
                return Err(SlugError::Length);
            }
            if let Some(c) = s
                .chars()
                .find(|c| !(c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-'))
            {
                return Err(SlugError::BadChar(c));
            }
            if s.starts_with('-') || s.ends_with('-') || s.contains("--") {
                return Err(SlugError::Dashes);
            }
            Ok(Slug(s.to_owned()))
        }
    }

    impl TryFrom<&str> for Slug {
        type Error = SlugError;
        fn try_from(s: &str) -> Result<Self, SlugError> {
            s.parse()
        }
    }

    impl fmt::Display for Slug {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.0)
        }
    }

    impl AsRef<str> for Slug {
        fn as_ref(&self) -> &str {
            &self.0
        }
    }

    // Sound: the derived Eq/Hash/Ord of a one-field struct agree with str's.
    impl Borrow<str> for Slug {
        fn borrow(&self) -> &str {
            &self.0
        }
    }
}

/// Exercise 3 [Level 3]: a typed repository with phantom IDs.
pub mod store {
    use std::cmp::Ordering;
    use std::collections::BTreeMap;
    use std::hash::{Hash, Hasher};
    use std::marker::PhantomData;

    /// An ID for rows of type `T`. `T` is never stored: the `fn() -> T` marker
    /// keeps `Id<T>` `Send + Sync` and owning nothing, whatever `T` is.
    pub struct Id<T> {
        raw: u64,
        _p: PhantomData<fn() -> T>,
    }

    impl<T> Id<T> {
        fn new(raw: u64) -> Self {
            Id {
                raw,
                _p: PhantomData,
            }
        }

        /// The raw number behind the ID.
        pub fn get(self) -> u64 {
            self.raw
        }
    }

    // Manual impls: no `T: Trait` bounds, unlike what `derive` would generate.
    impl<T> Clone for Id<T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<T> Copy for Id<T> {}
    impl<T> PartialEq for Id<T> {
        fn eq(&self, o: &Self) -> bool {
            self.raw == o.raw
        }
    }
    impl<T> Eq for Id<T> {}
    impl<T> Hash for Id<T> {
        fn hash<H: Hasher>(&self, h: &mut H) {
            self.raw.hash(h)
        }
    }
    impl<T> PartialOrd for Id<T> {
        fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
            Some(self.cmp(o))
        }
    }
    impl<T> Ord for Id<T> {
        fn cmp(&self, o: &Self) -> Ordering {
            self.raw.cmp(&o.raw)
        }
    }

    /// Rows of type `T`, keyed by `Id<T>`. IDs start at 1 and are never reused.
    pub struct Store<T> {
        rows: BTreeMap<Id<T>, T>,
        next: u64,
    }

    impl<T> Store<T> {
        pub fn new() -> Self {
            Store {
                rows: BTreeMap::new(),
                next: 1,
            }
        }

        /// Stores `row` and returns its new ID.
        pub fn insert(&mut self, row: T) -> Id<T> {
            let id = Id::new(self.next);
            self.next += 1;
            self.rows.insert(id, row);
            id
        }

        pub fn get(&self, id: Id<T>) -> Option<&T> {
            self.rows.get(&id)
        }

        pub fn remove(&mut self, id: Id<T>) -> Option<T> {
            self.rows.remove(&id)
        }

        /// The IDs currently stored, in ascending order.
        pub fn ids(&self) -> Vec<Id<T>> {
            self.rows.keys().copied().collect()
        }
    }

    // Written by hand for the same reason as the impls above:
    // `#[derive(Default)]` would require `T: Default`.
    impl<T> Default for Store<T> {
        fn default() -> Self {
            Store::new()
        }
    }
}

/// Exercise 4 [Level 4]: `NonEmptyVec` without `Deref`.
pub mod non_empty {
    /// A vector that always holds at least one element. It does not implement
    /// `Deref`, so `clear`, `truncate` and `drain` are not reachable:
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
            NonEmptyVec(vec![first])
        }

        pub fn push(&mut self, x: T) {
            self.0.push(x);
        }

        /// Removes and returns the last element, but never the only one:
        /// returns `None` when one element is left.
        pub fn pop(&mut self) -> Option<T> {
            if self.0.len() > 1 { self.0.pop() } else { None }
        }

        pub fn first(&self) -> &T {
            &self.0[0]
        }

        pub fn last(&self) -> &T {
            &self.0[self.0.len() - 1]
        }

        // No `is_empty`: it would always return false.
        #[allow(clippy::len_without_is_empty)]
        pub fn len(&self) -> usize {
            self.0.len()
        }

        pub fn as_slice(&self) -> &[T] {
            &self.0
        }

        pub fn iter(&self) -> std::slice::Iter<'_, T> {
            self.0.iter()
        }

        pub fn into_vec(self) -> Vec<T> {
            self.0
        }
    }

    impl<T: Ord> NonEmptyVec<T> {
        /// The largest element. No `Option`: the vector is never empty.
        pub fn max(&self) -> &T {
            self.0.iter().max().expect("invariant: non-empty")
        }
    }

    impl<T> TryFrom<Vec<T>> for NonEmptyVec<T> {
        /// The (empty) input vector, handed back.
        type Error = Vec<T>;
        fn try_from(v: Vec<T>) -> Result<Self, Vec<T>> {
            if v.is_empty() {
                Err(v)
            } else {
                Ok(NonEmptyVec(v))
            }
        }
    }

    impl<T> IntoIterator for NonEmptyVec<T> {
        type Item = T;
        type IntoIter = std::vec::IntoIter<T>;
        fn into_iter(self) -> Self::IntoIter {
            self.0.into_iter()
        }
    }

    impl<'a, T> IntoIterator for &'a NonEmptyVec<T> {
        type Item = &'a T;
        type IntoIter = std::slice::Iter<'a, T>;
        fn into_iter(self) -> Self::IntoIter {
            self.0.iter()
        }
    }
}
