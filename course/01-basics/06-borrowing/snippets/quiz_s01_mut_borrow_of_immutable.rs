// Lesson section 1 quiz: taking &mut of an immutable binding
// expect-error: E0596

fn main() {
    let x = 5;
    let m = &mut x;
    *m += 1;
}
