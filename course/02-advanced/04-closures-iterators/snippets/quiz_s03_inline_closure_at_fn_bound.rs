// Lesson section 3: Fn, FnMut and FnOnce
// expect-error: E0594

fn call_twice<F: Fn()>(f: F) {
    f();
    f();
}

fn main() {
    let mut n = 0;
    call_twice(|| n += 1);
}
