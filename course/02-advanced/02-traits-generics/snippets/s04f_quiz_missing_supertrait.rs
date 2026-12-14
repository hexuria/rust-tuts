// Lesson section 4: Default methods, supertraits and sealed traits (quiz)
// expect-error: E0277

use std::fmt::Display;

trait Named: Display {
    fn shout(&self) -> String {
        format!("{}!", self)
    }
}

struct City(&'static str);

impl Named for City {}

fn main() {}
