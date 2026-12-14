// Lesson section 2: Capture modes and disjoint fields
// expect-error: E0382

fn main() {
    let v = vec![1, 2, 3];
    let consume = || drop(v);
    println!("{v:?}");
    // error[E0382]: borrow of moved value: `v`
    consume();
}
