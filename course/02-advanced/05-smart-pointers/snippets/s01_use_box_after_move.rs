// Lesson section 1: Box: an owning pointer with one special power
// expect-error: E0382

fn main() {
    let b = Box::new(String::from("heap"));
    let s: String = *b;
    println!("{s}");
    println!("{b}"); // b was moved by `*b`
}
