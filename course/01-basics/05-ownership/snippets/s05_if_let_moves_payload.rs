// expect-error: E0382
// Lesson section 5: rustc: borrow of partially moved value: `opt`

fn main() {
    let opt = Some(String::from("o"));
    if let Some(s) = opt { println!("{s}"); }
    println!("{:?}", opt);
}
