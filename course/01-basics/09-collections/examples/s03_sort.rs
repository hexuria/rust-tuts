// Lesson section 3: Sorting and searching

fn main() {
    let mut v = vec![5, 3, 9, 1, 3];
    v.sort();                                   // ascending, stable
    println!("{v:?}");                          // [1, 3, 3, 5, 9]
    v.sort_by(|a, b| b.cmp(a));                 // descending
    println!("{v:?}");                          // [9, 5, 3, 3, 1]
    v.reverse();                                // or just reverse a sorted Vec
    println!("{v:?}");                          // [1, 3, 3, 5, 9]

    let mut words = vec!["pear", "fig", "banana", "kiwi"];
    words.sort_by_key(|w| w.len());             // by a derived key
    println!("{words:?}");                      // ["fig", "pear", "kiwi", "banana"]
    words.sort_unstable();                      // faster, may reorder equal items
    println!("{words:?}");                      // ["banana", "fig", "kiwi", "pear"]

    // Several keys: longest first, then alphabetical
    let mut w2 = vec!["bb", "a", "ccc", "aa", "c"];
    w2.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    println!("{w2:?}");                         // ["ccc", "aa", "bb", "a", "c"]

    // Searching
    println!("{}", v.contains(&5));             // true, linear scan
    println!("{:?}", v.binary_search(&5));      // Ok(3), needs a sorted slice
    println!("{:?}", v.binary_search(&4));      // Err(3): where 4 would go
    let pos = v.iter().position(|&x| x > 3);
    println!("{pos:?}");                        // Some(3)

    // Floats are not Ord: sort with total_cmp
    let mut f: Vec<f64> = vec![2.5, -1.0, 3.0];
    f.sort_by(|a, b| a.total_cmp(b));
    println!("{f:?}");                          // [-1.0, 2.5, 3.0]
}

// expect-stdout:
// [1, 3, 3, 5, 9]
// [9, 5, 3, 3, 1]
// [1, 3, 3, 5, 9]
// ["fig", "pear", "kiwi", "banana"]
// ["banana", "fig", "kiwi", "pear"]
// ["ccc", "aa", "bb", "a", "c"]
// true
// Ok(3)
// Err(3)
// Some(3)
// [-1.0, 2.5, 3.0]
