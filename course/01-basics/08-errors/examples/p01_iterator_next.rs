// Primer: Before the exercises

fn main() {
    let mut words = "  a   b\tc  ".split_whitespace();
    println!("{:?}", words.next()); // Some("a")
    println!("{:?}", words.next()); // Some("b")
    println!("{:?}", words.next()); // Some("c")
    println!("{:?}", words.next()); // None
    println!("{:?}", words.next()); // None again
}

// expect-stdout:
// Some("a")
// Some("b")
// Some("c")
// None
// None
