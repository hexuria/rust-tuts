// Primer: Before the exercises
fn main() {
    // Box and Vec forward == and {:?} to what they hold, and what they
    // hold may be unsized: str here, dyn Shape in exercise 3
    let a: Vec<Box<str>> = vec!["x".into(), "y".into()];
    let b: Vec<Box<str>> = vec!["x".into(), "y".into()];
    assert_eq!(a, b);
    println!("{}", *a[0] == *b[0]); // true
    println!("{a:?}"); // ["x", "y"]
}

// expect-stdout:
// true
// ["x", "y"]
