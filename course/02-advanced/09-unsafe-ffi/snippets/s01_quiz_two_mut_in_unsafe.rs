// Lesson section 1: What unsafe means (quiz: unsafe does not switch off the borrow checker)
// expect-error: E0499

fn main() {
    let mut v = vec![1, 2, 3];
    unsafe {
        let a = &mut v;
        let b = &mut v;
        a.push(4);
        b.push(5);
    }
}
