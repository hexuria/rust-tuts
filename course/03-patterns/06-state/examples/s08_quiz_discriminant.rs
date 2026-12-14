// Lesson section 8: Testing and debugging state machines
// Quiz: mem::discriminant compares variants, ignoring fields.

#![allow(dead_code)]
use std::mem::discriminant;

enum S { Locked { coins: u32 }, Unlocked }

fn main() {
    let a = S::Locked { coins: 1 };
    let b = S::Locked { coins: 5 };
    let c = S::Unlocked;
    println!("{} {}", discriminant(&a) == discriminant(&b), discriminant(&a) == discriminant(&c));
}

// expect-stdout:
// true false
