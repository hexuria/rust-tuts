// Lesson section 3: Floats, NaN, and why f64 isn't Eq (quiz)
// expect-error: E0277

fn main() {
    let mut v = vec![2.5, -1.0, 9.0];
    v.sort();
}
