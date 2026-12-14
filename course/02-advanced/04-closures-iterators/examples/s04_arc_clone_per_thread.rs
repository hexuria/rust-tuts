// Lesson section 4: move closures

use std::sync::Arc;
use std::thread;

fn main() {
    let data = Arc::new(vec![10, 20, 30]);
    let handles: Vec<_> = (0..3)
        .map(|i| {
            let data = Arc::clone(&data); // shadow: a new handle per thread
            thread::spawn(move || data[i] * 2)
        })
        .collect();
    let out: Vec<i32> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(out, [20, 40, 60]);
}
