// Lesson section 6: Panics and unwinding

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    panic_quietly();
    let m = Arc::new(Mutex::new(0));
    let m2 = Arc::clone(&m);
    let r = thread::spawn(move || {
        let mut g = m2.lock().unwrap();
        *g += 1;
        panic!("oops"); // g dropped during unwind: unlocked and poisoned
    })
    .join();
    println!("join is_err: {}", r.is_err());
    println!("poisoned: {}", m.is_poisoned());
    match m.lock() {
        Ok(g) => println!("ok {}", *g),
        Err(p) => println!("poisoned, value {}", *p.into_inner()),
    }
    m.clear_poison();
    println!("after clear: {}", m.is_poisoned());
}

fn panic_quietly() {
    std::panic::set_hook(Box::new(|_| {}));
}

// expect-stdout:
// join is_err: true
// poisoned: true
// poisoned, value 1
// after clear: false
