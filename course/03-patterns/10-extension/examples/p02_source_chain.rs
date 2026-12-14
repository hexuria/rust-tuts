// Primer: Before the exercises
// expect-stdout:
// reading level
// invalid digit found in string
// true
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct Wrapped {
    msg: &'static str,
    cause: ParseIntError,
}

impl fmt::Display for Wrapped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.msg)
    }
}

impl Error for Wrapped {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // `&self.cause` is a `&ParseIntError`; it coerces to `&dyn Error`.
        Some(&self.cause)
    }
}

fn main() {
    let cause = "x1".parse::<u8>().unwrap_err();
    let e = Wrapped { msg: "reading level", cause };

    let mut cur: Option<&dyn Error> = Some(&e);
    while let Some(layer) = cur {
        println!("{layer}"); // "reading level", then "invalid digit found in string"
        cur = layer.source();
    }

    // The `'static` in the signature is what makes downcasting possible.
    let inner = e.source().unwrap();
    println!("{}", inner.is::<ParseIntError>()); // true
}
