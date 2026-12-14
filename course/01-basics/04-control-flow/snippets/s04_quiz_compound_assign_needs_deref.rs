// expect-error: E0368
// Lesson section 4: quiz. `*=` does not auto-deref its left side.

fn main() {
    let mut v = vec![1, 2, 3];
    for x in &mut v { x *= 2; }
}
