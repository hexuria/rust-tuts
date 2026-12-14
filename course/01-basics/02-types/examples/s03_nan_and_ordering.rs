// Lesson section 3: Floats, NaN, and why f64 isn't Eq
#![allow(clippy::eq_op)] // comparing NaN with itself is the point of this example

fn main() {
    let n = f64::NAN;
    println!("{}", n == n);                       // false
    println!("{}", n.is_nan());                   // true: the only reliable test
    println!("{:?}", n.partial_cmp(&1.0));        // None
    println!("{}", [1.0, f64::NAN].contains(&f64::NAN)); // false
    println!("{:?}", f64::NAN.max(1.0));          // 1.0: min/max ignore a NaN operand

    // v.sort();                        // E0277: the trait bound `f64: Ord` is not satisfied
    // HashSet::<f64>::new().insert(x)  // E0599: `insert` exists, but its trait bounds (f64: Eq + Hash) were not satisfied

    let mut v = vec![2.5, -1.0, f64::NAN, 9.0];
    v.sort_by(f64::total_cmp);        // IEEE totalOrder: positive NaN sorts last
    println!("{v:?}");                // [-1.0, 2.5, 9.0, NaN]
}

// expect-stdout:
// false
// true
// None
// false
// 1.0
// [-1.0, 2.5, 9.0, NaN]
