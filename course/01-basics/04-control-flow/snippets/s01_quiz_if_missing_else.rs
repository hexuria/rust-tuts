// expect-error: E0317
// Lesson section 1: quiz. rustc: `if` may be missing an `else` clause

fn main() {
    let n = 3;
    let x: i32 = if n > 2 { 1 };
}
