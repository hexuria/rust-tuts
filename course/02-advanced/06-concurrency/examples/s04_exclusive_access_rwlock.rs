// Lesson section 4: Exclusive access needs no lock

use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    let mut m = Mutex::new(String::from("a"));
    // &mut access proves exclusivity: no locking needed.
    m.get_mut().unwrap().push('b');
    let s = m.into_inner().unwrap();
    assert_eq!(s, "ab");

    let shared = Arc::new(Mutex::new(Vec::new()));
    let hs: Vec<_> = (0..4)
        .map(|i| {
            let shared = Arc::clone(&shared);
            thread::spawn(move || shared.lock().unwrap().push(i))
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    // All clones are gone, so we can take the value out.
    let mut v = Arc::try_unwrap(shared).unwrap().into_inner().unwrap();
    v.sort();
    assert_eq!(v, [0, 1, 2, 3]);

    let cfg = RwLock::new(10);
    {
        let r1 = cfg.read().unwrap();
        let r2 = cfg.read().unwrap(); // many readers at once
        assert_eq!(*r1 + *r2, 20);
        assert!(cfg.try_write().is_err()); // writer must wait
    }
    *cfg.write().unwrap() += 1;
    assert_eq!(*cfg.read().unwrap(), 11);
    println!("ok {v:?}");
}

// expect-stdout:
// ok [0, 1, 2, 3]
