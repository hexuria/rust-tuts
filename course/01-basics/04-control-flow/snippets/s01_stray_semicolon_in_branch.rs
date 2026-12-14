// expect-error: E0308
// Lesson section 1: pitfall. `1;` makes the first branch (), the second is an integer.

fn main() {
    let c = true;
    let v = if c { 1; } else { 2 };
}
