// Lesson section 5: Casting: `as` vs From / TryFrom

fn main() {
    println!("{}", 300i32 as u8);          // 44         300 = 0x12C, low byte 0x2C
    println!("{}", -1i32 as u32);          // 4294967295 same bits, reinterpreted
    println!("{}", 200u8 as i8);           // -56
    println!("{}", -1i8 as i32);           // -1         sign-extended
    println!("{}", -1i8 as u8 as i32);     // 255        zero-extended after the u8 step
    println!("{}", (1u64 << 40) as u32);   // 0          all set bits were above bit 31

    println!("{}", 3.99f64 as i32);        // 3          toward zero, not rounded
    println!("{}", 300.7f64 as u8);        // 255        saturated
    println!("{}", (-1.5f64) as u8);       // 0          saturated
    println!("{}", f64::NAN as i32);       // 0
    println!("{}", 16_777_217i32 as f32);  // 16777216   f32 has a 24-bit significand

    let x: i32 = -5;
    println!("{}", x as usize);            // 18446744073709551611 on 64-bit: a classic indexing bug
}

// expect-stdout:
// 44
// 4294967295
// -56
// -1
// 255
// 0
// 3
// 255
// 0
// 0
// 16777216
// 18446744073709551611
