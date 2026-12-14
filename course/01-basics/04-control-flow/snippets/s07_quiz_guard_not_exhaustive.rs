// expect-error: E0004
// Lesson section 7: quiz. rustc: non-exhaustive patterns: `1_u8..=u8::MAX` not covered

fn main() {
    let n: u8 = 5;
    match n {
        0 => println!("zero"),
        x if x > 0 => println!("positive"),
    }
}
