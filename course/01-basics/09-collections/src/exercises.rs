//! Exercises for lesson 9, Collections: Vec, String and HashMap.
//!
//! Replace each `todo!()` and run `cargo test -p basics-09-collections`.
//! The reference solutions are in `src/solutions.rs`.

use std::collections::{BTreeMap, VecDeque};

/// Exercise 1 (warm-up): remove duplicates, keeping first-occurrence order.
///
/// `[3, 1, 3, 2, 1]` gives `[3, 1, 2]`. Unlike `Vec::dedup`, duplicates do not
/// have to be next to each other. The output keeps the order in which each
/// value first appeared (so sorting the input is not allowed).
pub fn dedup_keep_first(items: &[i32]) -> Vec<i32> {
    let _ = items;
    todo!("exercise 1")
}

/// Exercise 2 (easy-medium): run-length encode the chars of a string.
///
/// Each run of the same char becomes the char followed by the run length:
/// `"aaabcc"` gives `"a3b1c2"`, `""` gives `""`. Work on chars, not bytes:
/// `"ééx"` gives `"é2x1"`.
pub fn run_length(s: &str) -> String {
    let _ = s;
    todo!("exercise 2")
}

/// Exercise 3 (medium): the `k` most frequent words.
///
/// A word is a maximal run of alphanumeric chars (`char::is_alphanumeric`),
/// compared in lowercase. Return up to `k` `(word, count)` pairs, highest
/// count first; equal counts are ordered alphabetically by word.
/// `top_words("b a B c a b", 2)` gives `[("b", 3), ("a", 2)]`.
pub fn top_words(text: &str, k: usize) -> Vec<(String, usize)> {
    let _ = (text, k);
    todo!("exercise 3")
}

/// Exercise 4 (medium-hard): group anagrams.
///
/// The key of a word is its lowercase chars, sorted, collected into a
/// `String` (`"Listen"` has key `"eilnst"`). Each key maps to the words that
/// have it, in input order and as written. Because the map is a `BTreeMap`,
/// iterating it visits the keys in sorted order.
pub fn group_anagrams(words: &[&str]) -> BTreeMap<String, Vec<String>> {
    let _ = words;
    todo!("exercise 4")
}

/// Exercise 5 (hard): remember only the last `cap` values pushed.
///
/// The fields are given. A buffer made with `LastN::new(0)` stores nothing.
#[derive(Debug)]
pub struct LastN {
    cap: usize,
    items: VecDeque<i32>,
}

impl LastN {
    /// An empty buffer that keeps at most `cap` values.
    pub fn new(cap: usize) -> Self {
        let _ = cap;
        todo!("exercise 5")
    }

    /// Add a value, dropping the oldest one when the buffer is full.
    pub fn push(&mut self, x: i32) {
        let _ = (x, self.cap, &self.items);
        todo!("exercise 5")
    }

    /// How many values are stored (never more than `cap`).
    pub fn len(&self) -> usize {
        todo!("exercise 5")
    }

    /// True when nothing is stored.
    pub fn is_empty(&self) -> bool {
        todo!("exercise 5")
    }

    /// The stored values, oldest first.
    pub fn to_vec(&self) -> Vec<i32> {
        todo!("exercise 5")
    }

    /// The mean of the stored values, or `None` when empty.
    /// Sum in `i64` so that large `i32` values cannot overflow.
    pub fn average(&self) -> Option<f64> {
        todo!("exercise 5")
    }
}
