// Primer: Before the exercises
// expect-stdout:
// 2 5
// 2 3
// still here: ["ab", "cde"]

use std::collections::BTreeSet;

fn main() {
    let v = vec![String::from("ab"), String::from("cde")];
    // `for s in &v` calls IntoIterator::into_iter(&v); the items are &String.
    let count = (&v).into_iter().count(); // count() consumes the iterator, not `v`
    let mut len = 0;
    for s in &v {
        len += s.len();
    }
    println!("{count} {len}"); // 2 5

    // Other collections implement IntoIterator for a reference too.
    let set = BTreeSet::from([String::from("a"), String::from("bb")]);
    let lens: usize = (&set).into_iter().map(|s| s.len()).sum();
    println!("{} {lens}", (&set).into_iter().count()); // 2 3
    println!("still here: {v:?}"); // still here: ["ab", "cde"]
}
