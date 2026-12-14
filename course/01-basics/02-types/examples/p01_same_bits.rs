// Primer: Mental model
fn main() {
    let b: u8 = 200;
    println!("{b:08b}");                  // 11001000
    println!("{}", b as i8);              // -56: the same bits, read as signed
    println!("{}", size_of::<char>());    // 4
}

// expect-stdout:
// 11001000
// -56
// 4
