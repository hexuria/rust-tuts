// Overview section 1: Variables, mutability and shadowing

fn main() {
    let x = 5;
    // x = 6;        // error[E0384]: cannot assign twice to immutable variable

    let mut y = 5;
    y = 6;            // fine

    let spaces = "   ";
    let spaces = spaces.len(); // shadowing: &str becomes usize
    println!("{x} {y} {spaces}"); // 5 6 3
}

// expect-stdout:
// 5 6 3
