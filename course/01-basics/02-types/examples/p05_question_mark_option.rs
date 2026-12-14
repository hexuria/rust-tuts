// Primer: Before the exercises
fn double_small(s: &str) -> Option<u8> {
    let n: u32 = s.parse().ok()?;        // Result -> Option, then ? returns None early
    let doubled = n.checked_mul(2)?;     // None on overflow
    u8::try_from(doubled).ok()           // None if it does not fit in a u8
}

fn main() {
    println!("{:?}", double_small("100"));   // Some(200)
    println!("{:?}", double_small("200"));   // None
    println!("{:?}", double_small("x"));     // None
}

// expect-stdout:
// Some(200)
// None
// None
