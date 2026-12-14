// Lesson section 1: Threads, spawn and join (borrowing a local without `move`)
// expect-error: E0373

use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let handle = thread::spawn(|| {
        println!("{v:?}");
    });
    handle.join().unwrap();
}
