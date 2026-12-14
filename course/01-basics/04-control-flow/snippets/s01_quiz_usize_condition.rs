// expect-error: E0308
// Lesson section 1: quiz option B. A usize is not a condition.

fn main() {
    let items = vec![1];
    if items.len() { println!("non-empty"); }
}
