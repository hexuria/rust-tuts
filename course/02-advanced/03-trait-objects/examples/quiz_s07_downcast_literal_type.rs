// Lesson section 7: Upcasting and downcasting

use std::any::Any;

fn main() {
    let b: Box<dyn Any> = Box::new(5);
    println!("{:?}", b.downcast_ref::<i64>());
}

// expect-stdout:
// None
