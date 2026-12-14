// Primer: Before the exercises
fn main() {
    let big = u8::MAX; // 255
    println!("{:?}", big.checked_add(1)); // None
    println!("{}", big.wrapping_add(1)); // 0
    println!("{}", big.saturating_add(1)); // 255
    println!("{:?}", big.overflowing_add(1)); // (0, true)
    println!("{:?}", 200u8.checked_add(55)); // Some(255)
}

// expect-stdout:
// None
// 0
// 255
// (0, true)
// Some(255)
