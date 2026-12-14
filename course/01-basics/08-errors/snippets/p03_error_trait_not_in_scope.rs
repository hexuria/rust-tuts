// Primer: Before the exercises
// expect-error: E0599

#[derive(Debug)]
struct Oops;

impl std::fmt::Display for Oops {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "oops")
    }
}

impl std::error::Error for Oops {}

fn main() {
    let e = Oops;
    println!("{}", e.source().is_none()); // error[E0599]: no method named `source` found
}
