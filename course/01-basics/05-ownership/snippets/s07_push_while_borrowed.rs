// expect-error: E0502
// Lesson section 7: pitfall. `push` may reallocate while `first` points into the buffer.

fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
