// Lesson section 7: the entry API and word counting

use std::collections::HashMap;

fn main() {
    let text = "the cat saw the dog and the dog saw the cat";

    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;   // insert 0 if new, then add 1
    }

    // HashMap iteration order is unspecified: sort before printing
    let mut pairs: Vec<(&str, usize)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));  // count desc, word asc
    for (word, n) in &pairs {
        println!("{word}: {n}");
    }

    // or_default: the type's Default (0 for numbers, empty Vec, ...)
    let mut by_len: HashMap<usize, Vec<&str>> = HashMap::new();
    for word in ["ox", "cat", "be", "dog"] {
        by_len.entry(word.len()).or_default().push(word);
    }
    println!("{:?} {:?}", by_len[&2], by_len[&3]); // ["ox", "be"] ["cat", "dog"]

    // and_modify + or_insert: different code for "exists" and "new"
    let mut seen: HashMap<char, String> = HashMap::new();
    for c in "abca".chars() {
        seen.entry(c)
            .and_modify(|s| s.push_str(" again"))
            .or_insert_with(|| String::from("first"));
    }
    println!("{} | {}", seen[&'a'], seen[&'b']);   // first again | first
}

// expect-stdout:
// the: 4
// cat: 2
// dog: 2
// saw: 2
// and: 1
// ["ox", "be"] ["cat", "dog"]
// first again | first
