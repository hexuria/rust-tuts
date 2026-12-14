// Lesson section 3: the newtype workaround for the orphan rule

use std::fmt;

struct List(Vec<String>);   // a local type that wraps the foreign one

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

fn main() {
    let list = List(vec![String::from("a"), String::from("b")]);
    println!("{list}");   // [a, b]
}

// expect-stdout:
// [a, b]
