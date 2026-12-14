// Lesson section 8: Newtypes in std and the ecosystem

#![allow(dead_code)]
use std::mem::size_of;
use std::num::NonZero;

struct Port(NonZero<u16>);
struct Handle(u32);

fn main() {
    println!(
        "{} {} {}",
        size_of::<Option<Port>>(),
        size_of::<Option<Handle>>(),
        size_of::<Option<Box<Port>>>()
    );
}

// expect-stdout:
// 2 8 8
