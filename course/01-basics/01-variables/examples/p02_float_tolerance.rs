// Primer: Before the exercises
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn main() {
    let sum = 0.1 + 0.2;
    println!("{sum}");                 // 0.30000000000000004
    println!("{}", sum == 0.3);        // false
    println!("{}", close(sum, 0.3));   // true
}

// expect-stdout:
// 0.30000000000000004
// false
// true
