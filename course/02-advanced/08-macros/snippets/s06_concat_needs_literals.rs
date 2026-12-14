// expect-error
// Lesson section 6: Built-in macros worth knowing
// concat! takes literals only.

fn main() {
    let x = 1;
    let _ = concat!("x = ", x);
}
