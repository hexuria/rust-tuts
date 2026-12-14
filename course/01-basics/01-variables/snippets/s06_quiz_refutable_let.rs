// Lesson section 6: Destructuring in `let` (quiz)
// expect-error: E0005

fn main() {
    let v: Option<i32> = Some(3);
    let Some(x) = v;
    println!("{x}");
}
