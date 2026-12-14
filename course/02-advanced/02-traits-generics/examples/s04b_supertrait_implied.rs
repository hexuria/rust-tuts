// Lesson section 4: Default methods, supertraits and sealed traits

use std::fmt::{self, Display};

trait Named: Display {
    fn shout(&self) -> String {
        format!("{}!", self.to_string().to_uppercase())
    }
}

struct City(&'static str);

impl Display for City {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Named for City {}

fn announce<T: Named>(t: &T) -> String {
    format!("{t} -> {}", t.shout()) // `{t}` uses Display, implied by Named
}

fn main() {
    println!("{}", announce(&City("Oslo"))); // Oslo -> OSLO!
}

// expect-stdout:
// Oslo -> OSLO!
