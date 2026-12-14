// Lesson section 2: Capture modes and disjoint fields
// expect-error: E0499

fn main() {
    let mut n = 0;
    let mut add1 = || n += 1;
    let mut add2 = || n += 2;
    // error[E0499]: cannot borrow `n` as mutable more than once at a time
    add1();
    add2();
}
