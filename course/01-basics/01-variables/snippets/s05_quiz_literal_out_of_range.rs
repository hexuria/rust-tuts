// Lesson section 5: Type annotations and inference (quiz)
// expect-error

fn main() {
    let n = 300;
    let m: u8 = n;
    println!("{m}");
}
