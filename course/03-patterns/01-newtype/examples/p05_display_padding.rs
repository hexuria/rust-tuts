// Primer: Before the exercises

use std::fmt;

struct Raw(String);
struct Delegating(String);

impl fmt::Display for Raw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0) // writes the bytes, ignores width and alignment
    }
}

impl fmt::Display for Delegating {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f) // passes the formatter, flags included, to str
    }
}

fn main() {
    println!("[{:>6}]", Raw("ab".into())); // [ab]
    println!("[{:>6}]", Delegating("ab".into())); // [    ab]
}

// expect-stdout:
// [ab]
// [    ab]
