// Lesson section 8: Collecting, folding and performance
// expect-error: E0283

fn main() {
    let v = vec![1, 2, 3];
    let total = v.iter().sum();
    // error[E0283]: type annotations needed
    // note: the type must implement `Sum<&i32>`
    println!("{total}");
}
