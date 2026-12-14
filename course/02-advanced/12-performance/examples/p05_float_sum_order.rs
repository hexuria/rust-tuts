// Primer: Before the exercises

fn main() {
    let (a, b, c) = (0.1_f64, 0.2, 0.3);
    println!("{}", (a + b) + c); // 0.6000000000000001
    println!("{}", a + (b + c)); // 0.6

    // Exactly representable values (halves, quarters, small integers) add exactly.
    println!("{}", [2.0_f32, 0.5].iter().sum::<f32>() == 2.5); // true
}

// expect-stdout:
// 0.6000000000000001
// 0.6
// true
