// Lesson section 1: join returns a Result (quiz: formatted panic payload)

use std::thread;

fn main() {
    let h = thread::spawn(|| -> u32 {
        let n = 7;
        panic!("bad value {n}");
    });
    let err = h.join().unwrap_err();
    println!("{:?}", err.downcast_ref::<&str>());
}

// expect-stdout:
// None
