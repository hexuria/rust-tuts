// expect-error: E0382
// Lesson section 2: rustc: borrow of moved value: `s1`

fn main() {
    let s1 = String::from("hi");
    let s2 = s1;
    println!("{s1}");
}
