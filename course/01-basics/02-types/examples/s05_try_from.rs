// Lesson section 5: Casting: `as` vs From / TryFrom

fn main() {
    println!("{:?}", u8::try_from(200i32));   // Ok(200)
    println!("{:?}", u8::try_from(300i32));   // Err(TryFromIntError(PosOverflow))
    let r: Result<u8, _> = 1000u32.try_into();
    println!("{r:?}");                        // Err(TryFromIntError(PosOverflow))

    fn to_index(i: i64) -> Option<usize> {
        usize::try_from(i).ok()     // negative or too big -> None
    }
    println!("{:?} {:?}", to_index(3), to_index(-1));   // Some(3) None
}

// expect-stdout:
// Ok(200)
// Err(TryFromIntError(PosOverflow))
// Err(TryFromIntError(PosOverflow))
// Some(3) None
