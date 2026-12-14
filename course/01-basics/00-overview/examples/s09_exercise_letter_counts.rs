// Overview section 9: Collections (exercise solution, plus a main that calls it)

use std::collections::BTreeMap;

fn letter_counts(s: &str) -> BTreeMap<char, usize> {
    let mut counts = BTreeMap::new();
    for c in s.chars().filter(|c| c.is_alphabetic()) {
        *counts.entry(c.to_ascii_lowercase()).or_insert(0) += 1;
    }
    counts
}

fn main() {
    println!("{:?}", letter_counts("Hello, World")); // {'d': 1, 'e': 1, 'h': 1, 'l': 3, 'o': 2, 'r': 1, 'w': 1}
}

// expect-stdout:
// {'d': 1, 'e': 1, 'h': 1, 'l': 3, 'o': 2, 'r': 1, 'w': 1}
