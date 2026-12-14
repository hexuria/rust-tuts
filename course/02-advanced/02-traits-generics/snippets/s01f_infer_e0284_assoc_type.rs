// Lesson section 1: Generics and monomorphization
// expect-error: E0284

fn main() {
    let n = "42".parse().unwrap();
    println!("{n}");
}
