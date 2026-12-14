// expect-error: E0308
// Lesson section 3: quiz. An `if` without `else` must have type ().

fn abs(n: i32) -> i32 {
    if n < 0 { -n }
    n
}
