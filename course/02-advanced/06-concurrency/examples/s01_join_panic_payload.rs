// Lesson section 1: join returns a Result, and panics travel through it

use std::thread;

fn main() {
    let h = thread::spawn(|| {
        panic!("boom");
    });
    let err = h.join().unwrap_err();
    let msg = err.downcast_ref::<&str>().unwrap();
    println!("caught: {msg}");
    assert_eq!(*msg, "boom");

    let h2 = thread::spawn(|| -> u32 {
        let n = 7;
        panic!("bad value {n}");
    });
    let err2 = h2.join().unwrap_err();
    assert!(err2.downcast_ref::<&str>().is_none());
    let s = err2.downcast_ref::<String>().unwrap();
    println!("caught: {s}");
    assert_eq!(s, "bad value 7");
}

// expect-stdout:
// caught: boom
// caught: bad value 7
