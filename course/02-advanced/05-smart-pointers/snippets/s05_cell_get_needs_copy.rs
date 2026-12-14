// Lesson section 5: Cell: mutation without references
// expect-error: E0599

use std::cell::Cell;

fn main() {
    let c = Cell::new(String::from("x"));
    let s = c.get();
    println!("{s}");
}
