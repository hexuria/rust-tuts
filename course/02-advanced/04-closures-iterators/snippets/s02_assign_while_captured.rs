// Lesson section 2: Capture modes and disjoint fields
// expect-error: E0506

fn main() {
    let mut n = 0;
    let peek = || n + 1;
    n = 5;
    // error[E0506]: cannot assign to `n` because it is borrowed
    println!("{}", peek());
}
