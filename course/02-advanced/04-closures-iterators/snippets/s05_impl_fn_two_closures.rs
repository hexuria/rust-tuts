// Lesson section 5: Returning and storing closures
// expect-error: E0308

fn pick(double: bool, k: i32) -> impl Fn(i32) -> i32 {
    if double { move |x| x * k } else { move |x| x + k }
    // error[E0308]: `if` and `else` have incompatible types
}
