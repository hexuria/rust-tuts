// Lesson section 8: Newtypes in std and the ecosystem

use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let mut heap = BinaryHeap::new();
    for (prio, task) in [(2, "write"), (9, "deploy"), (5, "test")] {
        heap.push(Reverse((prio, task)));
    }
    let order: Vec<&str> = std::iter::from_fn(|| heap.pop().map(|Reverse((_, t))| t)).collect();
    println!("{order:?}");
}

// expect-stdout:
// ["write", "test", "deploy"]
