// Primer: Before the exercises

use std::cmp::Ordering;

fn main() {
    println!("{:?}", 3.cmp(&5));                 // Less
    println!("{:?}", "pear".cmp("fig"));         // Greater
    println!("{}", 3.cmp(&5) == Ordering::Less); // true
    let a = ("fig", 2);
    let b = ("apple", 2);
    // count descending (note b before a), then word ascending
    let order = b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0));
    println!("{order:?}");                       // Greater: a goes after b
}

// expect-stdout:
// Less
// Greater
// true
// Greater
