// Primer: Before the exercises
use std::collections::HashMap;

fn main() {
    let line = "The  cat\tthe end ";
    // split_whitespace skips runs of spaces and tabs; split(' ') would yield ""
    let words: Vec<&str> = line.split_whitespace().collect();
    println!("{words:?}"); // ["The", "cat", "the", "end"]

    let mut counts: HashMap<String, usize> = HashMap::new();
    for w in words {
        *counts.entry(w.to_lowercase()).or_insert(0) += 1; // or_insert returns &mut usize
    }
    println!("{}", counts["the"]); // 2 (indexing panics if the key is missing)

    // Two maps are equal when they hold the same pairs, in any order
    let other = HashMap::from([("end".to_string(), 1), ("cat".to_string(), 1), ("the".to_string(), 2)]);
    println!("{}", counts == other); // true
}

// expect-stdout:
// ["The", "cat", "the", "end"]
// 2
// true
