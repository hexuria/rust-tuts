// Lesson section 1: Threads, spawn and join (`move` closure, result through `join`)

use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let handle = thread::spawn(move || {
        let sum: i32 = v.iter().sum();
        sum * 2
    });
    let doubled = handle.join().unwrap();
    println!("{doubled}");
    assert_eq!(doubled, 12);
}

// expect-stdout:
// 12
