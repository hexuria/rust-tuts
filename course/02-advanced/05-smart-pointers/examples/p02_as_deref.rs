// Primer: Before the exercises
fn main() {
    let boxed: Option<Box<String>> = Some(Box::new("hi".to_string()));

    // Option<Box<String>> -> Option<&String>: borrows through the Box
    let r: Option<&String> = boxed.as_deref();
    let copy = r; // Option<&T> is Copy, so r is still usable
    println!("{:?} {:?}", r.map(|s| s.len()), copy); // Some(2) Some("hi")

    let mut slot: Option<Box<String>> = Some(Box::new("a".to_string()));
    if let Some(s) = slot.as_deref_mut() {
        s.push('!'); // s is &mut String
    }
    println!("{slot:?}"); // Some("a!")
}

// expect-stdout:
// Some(2) Some("hi")
// Some("a!")
