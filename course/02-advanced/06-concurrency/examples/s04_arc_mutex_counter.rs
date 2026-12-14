// Lesson section 4: Shared state with Arc, Mutex and RwLock

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..8 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                *counter.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }

    println!("{}", *counter.lock().unwrap());
    assert_eq!(*counter.lock().unwrap(), 8000);
}

// expect-stdout:
// 8000
