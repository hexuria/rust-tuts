// Lesson section 8: Collecting, folding and performance

use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    let words = ["apple", "bob", "apple", "cat"];

    let set: HashSet<&str> = words.iter().copied().collect();
    assert_eq!(set.len(), 3);
    let lens: HashMap<&str, usize> = words.iter().map(|w| (*w, w.len())).collect();
    assert_eq!(lens["bob"], 3);
    let initials: String = words.iter().map(|w| w.chars().next().unwrap()).collect();
    assert_eq!(initials, "abac");

    // fold builds any accumulator, here a word count
    let counts = words.iter().fold(BTreeMap::new(), |mut m, w| {
        *m.entry(*w).or_insert(0) += 1;
        m
    });
    assert_eq!(counts.into_iter().collect::<Vec<_>>(), [("apple", 2), ("bob", 1), ("cat", 1)]);

    // partition and unzip split one stream into two collections
    let (even, odd): (Vec<i32>, Vec<i32>) = (1..=6).partition(|n| n % 2 == 0);
    assert_eq!((even, odd), (vec![2, 4, 6], vec![1, 3, 5]));
    let (a, b): (Vec<i32>, Vec<char>) = [(1, 'x'), (2, 'y')].into_iter().unzip();
    assert_eq!((a, b), (vec![1, 2], vec!['x', 'y']));
}
