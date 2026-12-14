// Primer: Before the exercises
fn main() {
    println!("{:?}", "3, 4".split_once(','));    // Some(("3", " 4"))
    println!("{:?}", "1,2,3".split_once(','));   // Some(("1", "2,3"))
    println!("{:?}", "3;4".split_once(','));     // None
    println!("{:?}", " 4".trim().parse::<i32>()); // Ok(4)
}

// expect-stdout:
// Some(("3", " 4"))
// Some(("1", "2,3"))
// None
// Ok(4)
