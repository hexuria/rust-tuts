// expect-error: E0689
// Lesson section 3: `0..10.step_by(3)` parses as `0..(10.step_by(3))`.

fn main() {
    for i in 0..10.step_by(3) { println!("{i}"); }
}
