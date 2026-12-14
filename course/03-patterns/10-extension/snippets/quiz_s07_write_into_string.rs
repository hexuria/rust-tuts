// Lesson section 07: Preludes: the std prelude and edition preludes (quiz)
// expect-error: E0599

fn main() {
    let mut s = String::new();
    write!(s, "{}-{}", 1, 2).unwrap();
    println!("{s}");
}
