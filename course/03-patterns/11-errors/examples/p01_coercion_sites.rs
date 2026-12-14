// Primer: Before the exercises
// expect-stdout:
// invalid digit found in string
// true
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct BadValue {
    source: Option<ParseIntError>,
}

impl fmt::Display for BadValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("bad value")
    }
}

impl Error for BadValue {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // Each `Some(e)` is a call with a known expected type, so `e` coerces.
        match &self.source {
            Some(e) => Some(e),
            None => None,
        }
    }
}

// The same thing with a combinator: inside the closure nothing says which
// type is wanted, so the cast to the trait object type is written out.
fn source_of(e: &BadValue) -> Option<&(dyn Error + 'static)> {
    e.source.as_ref().map(|s| s as &(dyn Error + 'static))
}

fn main() {
    let e = BadValue { source: "12a".parse::<u32>().err() };
    println!("{}", e.source().unwrap()); // invalid digit found in string
    println!("{}", source_of(&e).is_some()); // true
}
