// Lesson section 3: Fn, FnMut and FnOnce
// expect-error: E0525

fn call_twice<F: Fn()>(f: F) {
    f();
    f();
}

fn main() {
    let mut n = 0;
    let inc = || n += 1;
    call_twice(inc);
    // error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`
}
