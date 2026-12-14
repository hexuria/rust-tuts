// Lesson section 2: Deref and DerefMut: what makes a pointer feel like a pointer
// expect-error: E0308

fn main() {
    let b = Box::new(String::from("hi"));
    println!("{}", b == "hi");
}
