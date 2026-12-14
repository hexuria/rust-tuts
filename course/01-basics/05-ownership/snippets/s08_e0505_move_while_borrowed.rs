// expect-error: E0505
// Lesson section 8: rustc: cannot move out of `s` because it is borrowed

fn main() {
    let s = String::from("hi");
    let r = &s;
    let t = s;
    println!("{r}");
}
