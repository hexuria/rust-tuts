// expect-error: E0571
// Lesson section 2: quiz option A. rustc: `break` with value from a `for` loop

fn main() {
    let r = for i in 0..3 { if i == 1 { break i; } };
}
