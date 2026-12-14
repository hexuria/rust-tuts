// Lesson section 7: Type inference, annotations and the turbofish (quiz)
// expect-error: E0284

fn main() {
    let n = "5".parse().unwrap();
    println!("{n}");
}
