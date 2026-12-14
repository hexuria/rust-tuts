// expect-error: E0308
// Lesson section 8: quiz. Only non-capturing closures coerce to fn pointers.

fn main() {
    let k = 3;
    let f: fn(i32) -> i32 = |x| x * k;
}
