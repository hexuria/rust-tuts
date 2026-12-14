// Lesson section 1: `let` and immutability by default
// expect-error: E0384

fn main() {
    let x = 5;
    println!("{x}");
    x = 6;              // error[E0384]: cannot assign twice to immutable variable `x`
}
