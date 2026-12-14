// expect-error: E0308
// Lesson section 7: a closure gets one concrete parameter type.

fn main() {
    let id = |x| x;
    let a = id(1);
    let b = id("one");
}
