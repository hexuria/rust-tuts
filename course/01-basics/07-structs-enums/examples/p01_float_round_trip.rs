// Primer: Before the exercises

fn main() {
    let c = 0.1_f64;
    let f = c * 9.0 / 5.0 + 32.0;
    let back = (f - 32.0) * 5.0 / 9.0;
    println!("{f}");                         // 32.18
    println!("{back}");                      // 0.09999999999999984
    println!("{}", back == c);               // false
    println!("{}", (back - c).abs() < 1e-9); // true
}

// expect-stdout:
// 32.18
// 0.09999999999999984
// false
// true
