// Primer: Before the exercises

fn main() {
    let big = i32::MAX;
    println!("{:?}", big.checked_add(big));  // None: the sum does not fit in i32
    println!("{}", big as i64 + big as i64); // 4294967294
    println!("{}", 7 / 2);                   // 3: integer division truncates
    println!("{}", 7 as f64 / 2 as f64);     // 3.5: `as` binds tighter than `/`
}

// expect-stdout:
// None
// 4294967294
// 3
// 3.5
