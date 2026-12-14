// expect-error: E0434
// Lesson section 1: quiz. A nested fn item cannot capture a local variable.

fn main() {
    let factor = 3;
    fn triple(x: i32) -> i32 { x * factor }
    println!("{}", triple(2));
}
