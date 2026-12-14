// Primer: Why Rust does it this way
use std::mem::size_of;

trait Describe {
    fn describe(&self) -> String;
}

// Implemented after the fact, for types this crate did not write
impl Describe for i32 {
    fn describe(&self) -> String {
        format!("the number {self}")
    }
}
impl Describe for Vec<u8> {
    fn describe(&self) -> String {
        format!("{} bytes", self.len())
    }
}

fn main() {
    let items: [&dyn Describe; 2] = [&7, &vec![1u8, 2, 3]];
    for it in items {
        println!("{}", it.describe()); // the number 7, then 3 bytes
    }
    // The value carries no vtable pointer; only the pointer to it does
    println!("{} {}", size_of::<i32>(), size_of::<&dyn Describe>()); // 4 16
}

// expect-stdout:
// the number 7
// 3 bytes
// 4 16
