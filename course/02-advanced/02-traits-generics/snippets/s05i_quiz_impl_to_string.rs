// Lesson section 5: Blanket impls and coherence (quiz)
// expect-error: E0119
// The quiz impl with the `Celsius` (and its `Display` impl) from the section.

use std::fmt;

struct Celsius(f64);

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} C", self.0)
    }
}

impl ToString for Celsius {
    fn to_string(&self) -> String {
        format!("{} degrees", self.0)
    }
}

fn main() {}
