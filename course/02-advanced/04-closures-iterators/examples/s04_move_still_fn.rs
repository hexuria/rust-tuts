// Lesson section 4: move closures

fn call_fn<F: Fn() -> usize>(f: &F) -> usize {
    f()
}

fn main() {
    let s = String::from("hello");
    let len = move || s.len(); // owns `s`, but only reads it: still Fn
    assert_eq!(call_fn(&len), 5);
    assert_eq!(call_fn(&len), 5);
}
