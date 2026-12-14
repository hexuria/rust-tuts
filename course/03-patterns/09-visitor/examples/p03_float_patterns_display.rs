// Primer: Before the exercises
fn main() {
    for x in [2.0_f64, 0.5, -0.0, 1e21] {
        println!("{x}"); // 2, then 0.5, then -0, then 1000000000000000000000
    }
    // A float literal pattern compares with ==, and -0.0 == 0.0
    for x in [0.0_f64, -0.0, 1.0] {
        let kind = match x {
            0.0 => "zero",
            1.0 => "one",
            _ => "other",
        };
        println!("{x} is {kind}"); // 0 is zero, then -0 is zero, then 1 is one
    }
}

// expect-stdout:
// 2
// 0.5
// -0
// 1000000000000000000000
// 0 is zero
// -0 is zero
// 1 is one
