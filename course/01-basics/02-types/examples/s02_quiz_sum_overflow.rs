// Lesson section 2: Overflow: debug vs release, and saying what you mean (quiz)
// expect: panic

fn main() {
    let total: u8 = [100u8, 100, 100].iter().sum();
    println!("{total}");
}
