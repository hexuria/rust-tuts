// Primer: Before the exercises
use std::cell::Cell;

fn bump(c: &Cell<usize>) {
    c.set(c.get() + 1); // mutation through a shared reference
}

fn main() {
    let hits = Cell::new(0);
    let a = &hits;
    let b = &hits; // two shared references at once: fine
    bump(a);
    bump(b);
    println!("{}", hits.get()); // 2
    println!("{}", hits.replace(10)); // 2
    println!("{}", hits.into_inner()); // 10
}

// expect-stdout:
// 2
// 2
// 10
