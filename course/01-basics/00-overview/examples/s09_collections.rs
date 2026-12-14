// Overview section 9: Collections: Vec, String and HashMap

use std::collections::HashMap;

fn main() {
    let mut v = vec![3, 1, 2];
    v.push(5);
    v.sort();
    println!("{v:?} len {}", v.len());   // [1, 2, 3, 5] len 4
    println!("{:?}", v.get(10));         // None (v[10] would panic)

    let s = String::from("héllo");
    println!("{} bytes, {} chars", s.len(), s.chars().count()); // 6 bytes, 5 chars

    let mut counts: HashMap<&str, i32> = HashMap::new();
    for word in "a b a c a".split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    let mut pairs: Vec<(&str, i32)> = counts.into_iter().collect();
    pairs.sort();                        // HashMap order is unspecified: sort first
    println!("{pairs:?}");               // [("a", 3), ("b", 1), ("c", 1)]
}

// expect-stdout:
// [1, 2, 3, 5] len 4
// None
// 6 bytes, 5 chars
// [("a", 3), ("b", 1), ("c", 1)]
