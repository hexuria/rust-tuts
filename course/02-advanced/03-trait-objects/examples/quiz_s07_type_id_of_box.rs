// Lesson section 7: Upcasting and downcasting

use std::any::{Any, TypeId};

fn main() {
    let b: Box<dyn Any> = Box::new(5i32);
    println!("{}", b.type_id() == TypeId::of::<i32>());
}

// expect-stdout:
// false
