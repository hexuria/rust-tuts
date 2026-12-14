// expect-error: E0308
// Lesson section 1: `if n = 3` is an assignment of type (), not a bool.

fn main() {
    let mut n = 0;
    if n = 3 { println!("{n}"); }
}
