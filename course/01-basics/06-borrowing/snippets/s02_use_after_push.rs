// Lesson section 2: the same code with the last two lines swapped
// expect-error: E0502

fn main() {
    // Doesn't compile: swap the last two lines.
    let mut v = vec![1, 2, 3];
    let first = &v[0];     // immutable borrow occurs here
    v.push(4);             // mutable borrow occurs here
    println!("{first}");   // immutable borrow later used here
}
