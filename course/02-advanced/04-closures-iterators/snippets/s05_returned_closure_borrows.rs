// Lesson section 5: Returning and storing closures
// expect-error: E0373

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    |x| x + n
    // error[E0373]: closure may outlive the current function, but it borrows `n`, which is owned by the current function
}
