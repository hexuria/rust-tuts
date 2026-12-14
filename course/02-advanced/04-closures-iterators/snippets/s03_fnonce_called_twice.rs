// Lesson section 3: Fn, FnMut and FnOnce
// expect-error: E0382

fn main() {
    let s = String::from("token");
    let take = move || s;
    let a = take();
    let b = take();
    // error[E0382]: use of moved value: `take`
    // note: closure cannot be invoked more than once because it moves the variable `s` out of its environment
}
