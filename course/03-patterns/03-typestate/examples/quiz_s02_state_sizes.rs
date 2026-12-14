// Lesson section 2: Separate types per state vs one generic type with markers

#![allow(dead_code)]
use std::mem::size_of;

struct Disconnected;
struct Connected { session: u64 }

struct Client<S> { host: String, state: S }

fn main() {
    println!("{} {}", size_of::<Client<Disconnected>>(), size_of::<Client<Connected>>());
}

// expect-stdout:
// 24 32
