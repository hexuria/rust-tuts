// Lesson section 8: TryFrom for conversions that can fail

fn main() {
    let ok = u8::try_from(200i32);
    let too_big = u8::try_from(300i32);
    println!("{ok:?}");                              // Ok(200)
    println!("{too_big:?}");                         // Err(TryFromIntError(PosOverflow))

    let small: Result<i32, _> = 5i64.try_into();     // TryInto, the mirror of TryFrom
    println!("{small:?}");                           // Ok(5)
}

// expect-stdout:
// Ok(200)
// Err(TryFromIntError(PosOverflow))
// Ok(5)
