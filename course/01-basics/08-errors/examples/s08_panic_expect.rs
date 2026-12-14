// Lesson section 8: expect panics with your message, then the error's Debug form
// Panics with: PORT must be a number: ParseIntError { kind: InvalidDigit }
// expect: panic

fn main() {
    let p: u16 = "80a".parse().expect("PORT must be a number");
    println!("{p}");
}
