// Primer: Before the exercises
// expect-stdout:
// 56
// 8
// 8
// true
use std::mem::{size_of, size_of_val};

#[allow(dead_code)]
struct Inner {
    line: usize,
    key: Option<String>,
    message: String,
}

#[allow(dead_code)]
struct Opaque {
    inner: Box<Inner>,
}

fn main() {
    println!("{}", size_of::<Inner>()); // 56 on a 64-bit target
    println!("{}", size_of::<Opaque>()); // 8: one pointer
    // A Box is never null, so Result uses the null value to mean Ok(()).
    println!("{}", size_of::<Result<(), Opaque>>()); // 8
    // size_of_val asks the same question about a value you already have.
    let e = Opaque { inner: Box::new(Inner { line: 1, key: None, message: String::new() }) };
    println!("{}", size_of_val(&e) == size_of::<usize>()); // true
}
