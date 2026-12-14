// Lesson section 7: Condvar (`wait_while` and `wait_timeout_while`)

use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    let state = Arc::new((Mutex::new(false), Condvar::new()));
    let s2 = Arc::clone(&state);

    thread::spawn(move || {
        thread::sleep(Duration::from_millis(20));
        *s2.0.lock().unwrap() = true;
        s2.1.notify_all();
    });

    let (lock, cvar) = &*state;
    let ready = cvar.wait_while(lock.lock().unwrap(), |ready| !*ready).unwrap();
    assert!(*ready);
    drop(ready);

    // With a timeout: returns the guard plus whether it timed out.
    let flag = Mutex::new(false);
    let cv = Condvar::new();
    let (g, res) = cv
        .wait_timeout_while(flag.lock().unwrap(), Duration::from_millis(10), |f| !*f)
        .unwrap();
    assert!(res.timed_out());
    assert!(!*g);
    println!("ok");
}

// expect-stdout:
// ok
