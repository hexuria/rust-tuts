// Primer: Before the exercises
// expect-error: E0308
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
        // `as_ref` gives `Option<&ParseIntError>`, and an `Option` does not coerce.
        self.source.as_ref()
    }
}

fn main() {
    let e = BadValue { source: None };
    println!("{}", e.source().is_none());
}
