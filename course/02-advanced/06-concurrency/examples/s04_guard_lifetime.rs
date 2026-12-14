// Lesson section 4: Guard lifetime is lock duration

use std::sync::Mutex;

fn expensive(v: &[i32]) -> i32 {
    v.iter().sum()
}

fn main() {
    let data = Mutex::new(vec![1, 2, 3]);

    // Bad: guard alive during the slow work.
    {
        let guard = data.lock().unwrap();
        let total = expensive(&guard);
        assert!(data.try_lock().is_err()); // still locked here
        println!("total {total}");
    } // guard dropped here

    // Better: copy out what you need, then release.
    let snapshot = data.lock().unwrap().clone(); // temporary guard dropped at the `;`
    assert!(data.try_lock().is_ok());
    let total = expensive(&snapshot);
    println!("total {total}");

    // Explicit early drop.
    let mut guard = data.lock().unwrap();
    guard.push(4);
    drop(guard);
    assert!(data.try_lock().is_ok());
    assert_eq!(data.lock().unwrap().len(), 4);
}

// expect-stdout:
// total 6
// total 6
