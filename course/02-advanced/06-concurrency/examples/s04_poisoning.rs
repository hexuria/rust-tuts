// Lesson section 4: Poisoning

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let m = Arc::new(Mutex::new(vec![1, 2, 3]));
    let m2 = Arc::clone(&m);

    let _ = thread::spawn(move || {
        let mut v = m2.lock().unwrap();
        v.push(4);
        panic!("died while holding the lock");
    })
    .join();

    assert!(m.is_poisoned());
    let result = m.lock();
    assert!(result.is_err());

    // Recover the guard anyway: the data is still there.
    let v = result.unwrap_or_else(|poisoned| poisoned.into_inner());
    println!("{:?}", *v);
    assert_eq!(*v, [1, 2, 3, 4]);
    drop(v);

    m.clear_poison();
    assert!(m.lock().is_ok());
}

// expect-stdout:
// [1, 2, 3, 4]
