// Lesson section 2 quiz: `last()` returns a reference that is used after the push
// expect-error: E0502

fn main() {
    let mut v = vec![1, 2, 3];
    let total: i32 = v.iter().sum();
    let last = v.last().unwrap();
    v.push(total);
    println!("{last}");
}
