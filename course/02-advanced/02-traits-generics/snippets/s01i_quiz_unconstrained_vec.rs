// Lesson section 1: Generics and monomorphization (quiz)
// expect-error: E0282

fn main() {
    let v = Vec::new();
    println!("{}", v.len());
}
