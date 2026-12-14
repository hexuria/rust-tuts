// Lesson section 3: Floats, NaN, and why f64 isn't Eq (quiz)
#![allow(clippy::eq_op)] // comparing NaN with itself is the point of this example

fn main() {
    let n = f64::NAN;
    println!("{} {}", n == n, n != n);
}

// expect-stdout:
// false true
