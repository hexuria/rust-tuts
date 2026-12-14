// Lesson section 2: Overflow: debug vs release, and saying what you mean

fn main() {
    let x: u8 = 250;
    println!("{:?}", x.checked_add(5));         // Some(255)
    println!("{:?}", x.checked_add(10));        // None
    println!("{}", x.wrapping_add(10));         // 4
    println!("{}", x.saturating_add(10));       // 255
    println!("{:?}", x.overflowing_add(10));    // (4, true)

    println!("{:?}", (-128i8).checked_abs());   // None: +128 doesn't fit in i8
    println!("{:?}", 5u32.checked_div(0));      // None instead of a panic
    println!("{}", 7u32.wrapping_mul(2_654_435_761)); // 1401181143, a typical hash step
}

// expect-stdout:
// Some(255)
// None
// 4
// 255
// (4, true)
// None
// None
// 1401181143
