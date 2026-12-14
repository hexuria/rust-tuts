// Lesson section 7: Condvar: wait for a condition without spinning

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

fn main() {
    let pair = Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));

    let consumer = {
        let pair = Arc::clone(&pair);
        thread::spawn(move || {
            let (lock, cvar) = &*pair;
            let mut got = Vec::new();
            while got.len() < 5 {
                let mut q = lock.lock().unwrap();
                // Re-check the condition after every wakeup (spurious wakeups happen).
                while q.is_empty() {
                    q = cvar.wait(q).unwrap();
                }
                got.push(q.pop_front().unwrap());
            }
            got
        })
    };

    for i in 0..5 {
        let (lock, cvar) = &*pair;
        lock.lock().unwrap().push_back(i);
        cvar.notify_one();
    }

    let got = consumer.join().unwrap();
    println!("{got:?}");
    assert_eq!(got, [0, 1, 2, 3, 4]);
}

// expect-stdout:
// [0, 1, 2, 3, 4]
