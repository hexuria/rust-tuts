// Lesson section 5: Type annotations and inference
// `parse` alone does not say which type to parse into.
// expect-error: E0284

fn main() {
    let n = "42".parse().unwrap();          // error[E0284]: type annotations needed
}
