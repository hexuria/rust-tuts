// Lesson section 2: quiz. Predict the result.

fn pass(s: String) -> String { s }

fn main() {
    let a = String::from("x");
    let b = pass(a);
    let a = b.clone() + "y";
    println!("{a} {b}");
}

// expect-stdout:
// xy x
