// Lesson section 3: Floats, NaN, and why f64 isn't Eq

fn main() {
    let x = 2.0;              // f64
    let y: f32 = 2.0;
    // let z: f64 = 1;       // E0308: expected `f64`, found integer (write 1.0)
    // let w = 5.0 / 2;      // E0277: cannot divide `{float}` by `{integer}`

    println!("{}", 0.1 + 0.2);          // 0.30000000000000004
    println!("{}", 0.1 + 0.2 == 0.3);   // false
    println!("{}", 1.0 / 0.0);          // inf  (no panic for floats)
    println!("{}", (-1.0f64).sqrt());   // NaN
    println!("{}", -0.0 == 0.0);        // true
    println!("{}", 0.1_f32 as f64);     // 0.10000000149011612: the f32 error becomes visible
}

// expect-stdout:
// 0.30000000000000004
// false
// inf
// NaN
// true
// 0.10000000149011612
