// Lesson section 1: What a closure really is
// expect-error: E0308

fn main() {
    let k = 3;
    let f: fn(i32) -> i32 = |x| x * k;
    // error[E0308]: mismatched types
    // note: closures can only be coerced to `fn` types if they do not capture any variables
}
