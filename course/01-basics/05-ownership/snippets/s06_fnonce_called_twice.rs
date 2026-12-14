// expect-error: E0382
// Lesson section 6: rustc: use of moved value: `c`
// note: closure cannot be invoked more than once because it moves the variable `s` out of its environment

fn main() {
    let s = String::from("x");
    let c = move || s;
    let a = c();
    let b = c();
}
