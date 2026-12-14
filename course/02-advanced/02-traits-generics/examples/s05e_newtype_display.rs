// Lesson section 5: Blanket impls and coherence

use std::fmt;

struct List(Vec<i32>);

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} items", self.0.len())
    }
}

fn main() {
    let l = List(vec![1, 2, 3]);
    println!("{l}, first = {}", l.0[0]); // 3 items, first = 1
}

// expect-stdout:
// 3 items, first = 1
