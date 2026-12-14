// Lesson section 7 quiz: what does insert return?

use std::collections::HashMap;

fn main() {
    let mut m = HashMap::new();
    m.insert("k", 1);
    let old = m.insert("k", 2);
    println!("{old:?} {}", m["k"]);
}

// expect-stdout:
// Some(1) 2
