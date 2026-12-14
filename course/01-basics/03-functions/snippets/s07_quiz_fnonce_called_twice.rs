// expect-error: E0382
// Lesson section 7: quiz. A closure that moves a capture out is only FnOnce.

fn main() {
    let s = String::from("bye");
    let f = move || drop(s);
    f();
    f();
}
