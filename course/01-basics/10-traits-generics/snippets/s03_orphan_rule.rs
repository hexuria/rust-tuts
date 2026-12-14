// Lesson section 3: the orphan rule, a std trait on a std type
// expect-error: E0117

use std::fmt;

impl fmt::Display for Vec<String> {   // error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.join(", "))
    }
}

fn main() {}
