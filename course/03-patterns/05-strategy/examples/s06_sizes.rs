// Lesson section 6: Function pointers: the humble strategy

use std::mem::{size_of, size_of_val};

fn double(x: i32) -> i32 { x * 2 }

fn main() {
    let k = 3i64;
    let item = double;                    // fn item: unique zero-sized type
    let ptr: fn(i32) -> i32 = double;     // fn pointer: one word
    let plain = |x: i32| x + 1;           // closure, no captures
    let capt = move |x: i64| x + k;       // closure capturing an i64
    let boxed: Box<dyn Fn(i32) -> i32> = Box::new(plain);
    println!("{} {} {} {} {} {}",
        size_of_val(&item), size_of_val(&ptr), size_of::<Option<fn(i32) -> i32>>(),
        size_of_val(&plain), size_of_val(&capt), size_of_val(&boxed));
}

// expect-stdout:
// 0 8 8 0 8 16
