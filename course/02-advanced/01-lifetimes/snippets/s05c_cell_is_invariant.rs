// Lesson section 5: Variance
// expect-error
// `Cell<T>` is invariant in `T`: a `Cell<&'static str>` is not a `Cell<&'a str>`.
// rustc: "the struct `Cell<T>` is invariant over the parameter `T`"

use std::cell::Cell;

fn shorten<'a>(c: Cell<&'static str>) -> Cell<&'a str> {
    c
}

fn main() {
    let c = shorten(Cell::new("x"));
    println!("{}", c.get());
}
