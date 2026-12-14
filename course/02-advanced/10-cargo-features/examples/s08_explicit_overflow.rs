// Lesson section 8: say what you mean, independent of the profile

fn main() {
    let x: u8 = std::hint::black_box(255);
    println!("{:?}", x.checked_add(1));     // None
    println!("{}", x.wrapping_add(1));      // 0
    println!("{}", x.saturating_add(1));    // 255
    println!("{:?}", x.overflowing_add(1)); // (0, true)
}

// expect-stdout:
// None
// 0
// 255
// (0, true)
