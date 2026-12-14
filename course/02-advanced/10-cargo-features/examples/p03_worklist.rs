// Primer: Before the exercises

use std::collections::{BTreeMap, BTreeSet};

fn main() {
    // Who pulls in whom. Note the cycle: a -> b -> a.
    let graph = BTreeMap::from([("a", vec!["b", "c"]), ("b", vec!["a"]), ("c", vec![])]);

    let mut seen = BTreeSet::new();
    let mut todo = vec!["a"];
    while let Some(node) = todo.pop() {
        if !seen.insert(node) {
            continue; // insert returned false: already expanded, so the cycle ends here
        }
        todo.extend(&graph[node]);
    }
    println!("{seen:?}"); // {"a", "b", "c"}
    println!("{}", seen.insert("a")); // false
}

// expect-stdout:
// {"a", "b", "c"}
// false
