// Lesson section 4: move closures
// expect-error: E0382

fn main() {
    let s = String::from("hello");
    let len = move || s.len();
    println!("{s}");
    // error[E0382]: borrow of moved value: `s`
    // help: consider cloning the value before moving it into the closure
    len();
}
