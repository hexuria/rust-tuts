// Lesson section 6: Failure and supervision
// Quiz: panic! with format arguments carries a String payload, not a &str.

use std::thread;

fn main() {
    let n = 7;
    let actor = thread::spawn(move || {
        panic!("bad input {n}");
    });
    let payload = actor.join().unwrap_err();
    if let Some(s) = payload.downcast_ref::<&str>() {
        println!("&str: {s}");
    } else if let Some(s) = payload.downcast_ref::<String>() {
        println!("String: {s}");
    } else {
        println!("unknown payload");
    }
}

// expect-stdout:
// String: bad input 7
