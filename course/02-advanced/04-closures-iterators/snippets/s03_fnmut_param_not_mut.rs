// Lesson section 3: Fn, FnMut and FnOnce
// expect-error: E0596

fn call_twice<F: FnMut()>(f: F) {
    f();
    // error[E0596]: cannot borrow `f` as mutable, as it is not declared as mutable
    f();
}
