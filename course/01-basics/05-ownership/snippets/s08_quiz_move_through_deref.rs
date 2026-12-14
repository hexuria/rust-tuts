// expect-error: E0507
// Lesson section 8: quiz option B. rustc: cannot move out of `*r` which is behind a shared reference

fn main() {
    let s = String::from("hi");
    let r = &s;
    let t = *r;
    println!("{r}");
}
