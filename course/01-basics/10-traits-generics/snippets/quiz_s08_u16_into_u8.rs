// Lesson section 8 quiz: u16 -> u8 can lose information, so there is no From
// expect-error: E0277

fn main() {
    let b: u8 = 300u16.into();     // error[E0277]: the trait bound `u8: From<u16>` is not satisfied
    println!("{b}");
}
