// Lesson section 9: comparing floating point numbers

fn approx_eq(a: f64, b: f64, tol: f64) -> bool {
    if a == b {
        return true;
    }
    if !a.is_finite() || !b.is_finite() {
        return false;
    }
    let diff = (a - b).abs();
    diff <= tol || diff <= tol * a.abs().max(b.abs())
}

fn main() {
    let sum: f64 = 0.1 + 0.2;
    println!("{sum}");                          // 0.30000000000000004
    println!("{}", sum == 0.3);                 // false
    println!("{}", (sum - 0.3).abs() < 1e-9);   // true
    println!("{}", f64::EPSILON);               // 0.0000000000000002220446049250313

    let a: f64 = 1e20;
    let b = a + 1e5;
    println!("{}", b - a);                      // 98304
    println!("{}", (a - b).abs() < 1e-9);       // false
    println!("{}", approx_eq(a, b, 1e-9));      // true

    let nan = f64::NAN;
    println!("{} {}", nan == nan, nan.is_nan()); // false true
}

// expect-stdout:
// 0.30000000000000004
// false
// true
// 0.0000000000000002220446049250313
// 98304
// false
// true
// false true
