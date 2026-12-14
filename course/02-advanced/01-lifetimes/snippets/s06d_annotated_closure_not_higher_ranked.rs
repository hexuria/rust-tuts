// Lesson section 6: Higher-ranked trait bounds
// expect-error

fn main() {
    let first_word = |s: &str| -> &str { s.split(' ').next().unwrap_or("") };
    println!("{}", first_word("hello world"));
}
