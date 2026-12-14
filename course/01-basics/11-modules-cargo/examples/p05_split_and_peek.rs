// Primer: Before the exercises
// expect-stdout:
// ["crate", "shop", "cart"]
// ["crate", ""]
// ["x", "", "y"]
// [""]
// peeked Some("super"), then took Some("super")

fn segments(s: &str) -> Vec<&str> {
    s.split("::").collect()
}

fn main() {
    println!("{:?}", segments("crate::shop::cart")); // ["crate", "shop", "cart"]
    println!("{:?}", segments("crate::")); // ["crate", ""]
    println!("{:?}", segments("x::::y")); // ["x", "", "y"]
    println!("{:?}", segments("")); // [""]

    // peek looks at the next item without taking it out of the iterator.
    let mut it = "super::pricing".split("::").peekable();
    let first = it.peek().copied();
    println!("peeked {first:?}, then took {:?}", it.next()); // peeked Some("super"), then took Some("super")
}
