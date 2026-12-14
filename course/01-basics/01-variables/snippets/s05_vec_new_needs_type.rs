// Lesson section 5: Type annotations and inference
// Nothing later pins the element type of `v`.
// expect-error: E0282

fn main() {
    let v = Vec::new();                     // error[E0282]: type annotations needed for `Vec<_>`
}
