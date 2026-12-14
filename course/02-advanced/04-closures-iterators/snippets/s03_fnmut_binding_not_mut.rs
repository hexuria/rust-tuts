// Lesson section 3: Fn, FnMut and FnOnce
// expect-error: E0596

fn main() {
    let mut n = 0;
    let inc = || n += 1;
    inc();
    // error[E0596]: cannot borrow `inc` as mutable, as it is not declared as mutable
}
