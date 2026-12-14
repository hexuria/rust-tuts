// Primer: Before the exercises
fn main() {
    let s = "a1b2c3";
    let digits: Vec<u32> = s.chars().filter_map(|c| c.to_digit(10)).collect();
    println!("{digits:?}");                  // [1, 2, 3]
    let total: u32 = digits.iter().sum();
    println!("{total}");                     // 6

    let xs = [3.0, f64::NAN, 1.0];
    let clean: Vec<f64> = xs.iter().copied().filter(|x| !x.is_nan()).collect();
    println!("{clean:?} {xs:?}");            // [3.0, 1.0] [3.0, NaN, 1.0]
}

// expect-stdout:
// [1, 2, 3]
// 6
// [3.0, 1.0] [3.0, NaN, 1.0]
