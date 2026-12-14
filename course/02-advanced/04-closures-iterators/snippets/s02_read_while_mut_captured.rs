// Lesson section 2: Capture modes and disjoint fields
// expect-error: E0502

fn main() {
    let mut n = 0;
    let mut inc = || n += 1;
    println!("{n}");
    // error[E0502]: cannot borrow `n` as immutable because it is also borrowed as mutable
    inc();
}
