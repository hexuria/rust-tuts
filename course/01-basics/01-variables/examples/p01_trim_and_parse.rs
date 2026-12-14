// Primer: Before the exercises
fn main() {
    let raw = " 3000 ";
    let raw = raw.trim();                       // a view into the same bytes, no copy
    println!("[{raw}]");                        // [3000]
    println!("{:?}", raw.parse::<u16>());       // Ok(3000)
    println!("{:?}", "70000".parse::<u16>());   // Err(ParseIntError { kind: PosOverflow })
    println!("{:?}", "+42".parse::<u16>());     // Ok(42)
}

// expect-stdout:
// [3000]
// Ok(3000)
// Err(ParseIntError { kind: PosOverflow })
// Ok(42)
