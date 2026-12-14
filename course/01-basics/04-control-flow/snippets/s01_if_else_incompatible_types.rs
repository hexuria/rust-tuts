// expect-error: E0308
// Lesson section 1: Type agreement. rustc: `if` and `else` have incompatible types

fn main() {
    let n = 3;
    let y = if n > 2 { 1 } else { "one" };
}
