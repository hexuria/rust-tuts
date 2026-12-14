// Lesson section 2: two live exclusive borrows of the same value
// expect-error: E0499

fn main() {
    let mut s = String::from("a");
    let r1 = &mut s;
    let r2 = &mut s;    // error[E0499]: cannot borrow `s` as mutable more than once at a time
    r1.push('b');
    r2.push('c');
}
