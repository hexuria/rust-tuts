// Primer: Common misconceptions
// expect-error: E0594

use std::collections::HashMap;

fn main() {
    let mut counts: HashMap<&str, i32> = HashMap::new();
    counts.insert("a", 1);
    counts["a"] = 2; // error[E0594]: cannot assign to data in an index of `HashMap<&str, i32>`
    println!("{counts:?}");
}
