// Lesson section 6: use, as, nested and glob imports

use std::collections::HashMap;     // a type: import the type itself
use std::fmt;                      // traits and functions: import the parent module
use std::fmt::Result as FmtResult; // `as` avoids a clash with the prelude's Result
use std::io::{self, Write};        // nested: io itself and io::Write

mod geometry {
    pub mod shapes {
        pub fn area(w: f64, h: f64) -> f64 {
            w * h
        }
    }
}

use geometry::shapes; // call it as shapes::area, so readers see where it comes from

struct Tag(&'static str);

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> FmtResult {
        write!(f, "<{}>", self.0)
    }
}

fn main() -> io::Result<()> {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    *counts.entry("a").or_insert(0) += 2;
    let mut out = io::stdout();
    writeln!(out, "{} {} {:?}", Tag("b"), shapes::area(2.0, 3.0), counts.get("a"))?;
    Ok(())
}

// expect-stdout:
// <b> 6 Some(2)
