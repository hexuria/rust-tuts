// Lesson section 1: What a closure really is
// expect-error: E0658

fn call<F: Fn<(i32,), Output = i32>>(f: F) -> i32 {
    // error[E0658]: the precise format of `Fn`-family traits' type parameters is subject to change
    f(1)
}
