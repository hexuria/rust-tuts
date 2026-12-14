// Lesson section 7, exercise 1 (starting code): the error to fix
// expect-error: E0502

fn main() {
    let mut scores = vec![10, 20];
    let top = &scores[0];
    scores.push(30);
    println!("{top} {scores:?}");
}
