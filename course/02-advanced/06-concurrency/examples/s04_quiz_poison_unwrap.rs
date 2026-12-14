// Lesson section 4: Poisoning (quiz: unwrap on a poisoned lock)
// expect: panic

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let m = Arc::new(Mutex::new(0));
    let m2 = Arc::clone(&m);
    let _ = thread::spawn(move || {
        let _g = m2.lock().unwrap();
        panic!("first");
    })
    .join();
    let _g = m.lock().unwrap();
}
