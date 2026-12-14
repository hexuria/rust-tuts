// Lesson section 5: Blanket impls and coherence

use std::fmt;

struct Celsius(f64);

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} C", self.0)
    }
}

fn main() {
    println!("{}", Celsius(21.5).to_string()); // 21.5 C
}

// expect-stdout:
// 21.5 C
