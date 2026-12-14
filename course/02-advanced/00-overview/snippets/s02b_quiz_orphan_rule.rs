// Overview section 2: Traits and generics (quiz)
// expect-error: E0117
// Neither `Display` nor `Vec<i32>` is defined in this crate: the orphan rule.

use std::fmt;

impl fmt::Display for Vec<i32> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} items", self.len())
    }
}

fn main() {}
