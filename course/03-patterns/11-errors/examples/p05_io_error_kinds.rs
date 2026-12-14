// Primer: Before the exercises
// expect-stdout:
// NotFound
// false
// Other disk on fire
use std::io::{self, ErrorKind};

fn main() {
    // A missing file is NotFound on every platform.
    let missing = std::fs::read_to_string("/no/such/dir/data.txt").unwrap_err();
    println!("{:?}", missing.kind()); // NotFound

    // Reading a directory fails too, but with a different kind.
    let dir = std::env::temp_dir();
    let e = std::fs::read_to_string(&dir).unwrap_err();
    println!("{}", e.kind() == ErrorKind::NotFound); // false

    // io::Error::other wraps any message or error with kind Other.
    let other = io::Error::other("disk on fire");
    println!("{:?} {other}", other.kind()); // Other disk on fire
}
