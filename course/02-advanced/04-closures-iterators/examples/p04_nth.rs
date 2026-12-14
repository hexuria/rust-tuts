// Primer: Before the exercises
fn main() {
    let mut it = 10..20;
    println!("{:?}", it.nth(0)); // Some(10): nth(0) is next()
    println!("{:?}", it.nth(2)); // Some(13): 11 and 12 are skipped
    println!("{:?}", it.nth(100)); // None, and the range is now used up
    println!("{:?}", it.next()); // None
}

// expect-stdout:
// Some(10)
// Some(13)
// None
// None
