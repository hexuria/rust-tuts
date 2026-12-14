//! Reference solutions for lesson 9, Collections: Vec, String and HashMap.
//!
//! Same API as `src/exercises.rs`. Run the tests against these with
//! `cargo test -p basics-09-collections --features solutions`.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

/// Exercise 1: remove duplicates, keeping the first occurrence of each value.
pub fn dedup_keep_first(items: &[i32]) -> Vec<i32> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for &x in items {
        if seen.insert(x) {
            out.push(x);
        }
    }
    out
}

/// Exercise 2: run-length encode the chars of a string.
pub fn run_length(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    let Some(mut current) = chars.next() else {
        return out;
    };
    let mut count = 1;
    for c in chars {
        if c == current {
            count += 1;
        } else {
            out.push(current);
            out.push_str(&count.to_string());
            current = c;
            count = 1;
        }
    }
    out.push(current);
    out.push_str(&count.to_string());
    out
}

/// Exercise 3: the `k` most frequent words, ties broken alphabetically.
pub fn top_words(text: &str, k: usize) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for word in text.split(|c: char| !c.is_alphanumeric()) {
        if !word.is_empty() {
            *counts.entry(word.to_lowercase()).or_insert(0) += 1;
        }
    }
    let mut pairs: Vec<(String, usize)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    pairs.truncate(k);
    pairs
}

/// Exercise 4: group words that are anagrams of each other.
pub fn group_anagrams(words: &[&str]) -> BTreeMap<String, Vec<String>> {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for &word in words {
        let mut letters: Vec<char> = word.to_lowercase().chars().collect();
        letters.sort();
        let key: String = letters.into_iter().collect();
        groups.entry(key).or_default().push(word.to_string());
    }
    groups
}

/// Exercise 5: remember only the last `cap` values pushed.
#[derive(Debug)]
pub struct LastN {
    cap: usize,
    items: VecDeque<i32>,
}

impl LastN {
    /// An empty buffer that keeps at most `cap` values.
    pub fn new(cap: usize) -> Self {
        LastN {
            cap,
            items: VecDeque::with_capacity(cap),
        }
    }

    /// Add a value, dropping the oldest one when the buffer is full.
    pub fn push(&mut self, x: i32) {
        if self.cap == 0 {
            return;
        }
        if self.items.len() == self.cap {
            self.items.pop_front();
        }
        self.items.push_back(x);
    }

    /// How many values are stored (never more than `cap`).
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// True when nothing is stored.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The stored values, oldest first.
    pub fn to_vec(&self) -> Vec<i32> {
        self.items.iter().copied().collect()
    }

    /// The mean of the stored values, or `None` when empty.
    pub fn average(&self) -> Option<f64> {
        if self.items.is_empty() {
            return None;
        }
        let sum: i64 = self.items.iter().map(|&x| x as i64).sum();
        Some(sum as f64 / self.items.len() as f64)
    }
}
