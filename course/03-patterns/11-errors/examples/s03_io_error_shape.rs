// Lesson section 03: Opaque error types

use std::io;

fn main() {
    // A bare kind: no message, no source, no allocation.
    let a = io::Error::from(io::ErrorKind::NotFound);
    // A kind plus any error (here a string) as the payload.
    let b = io::Error::new(io::ErrorKind::InvalidData, "header is 3 bytes, need 4");
    // Shorthand for ErrorKind::Other.
    let c = io::Error::other("disk on fire");

    for e in [&a, &b, &c] {
        println!("kind={:?} debug={e:?}", e.kind());
        println!("  to_string: {e}, has payload: {}", e.get_ref().is_some());
    }
    // The payload is an ordinary boxed error you can get back.
    let inner = b.into_inner().unwrap();
    println!("payload: {inner}");
}

// expect-stdout:
// kind=NotFound debug=Kind(NotFound)
//   to_string: entity not found, has payload: false
// kind=InvalidData debug=Custom { kind: InvalidData, error: "header is 3 bytes, need 4" }
//   to_string: header is 3 bytes, need 4, has payload: true
// kind=Other debug=Custom { kind: Other, error: "disk on fire" }
//   to_string: disk on fire, has payload: true
// payload: header is 3 bytes, need 4
