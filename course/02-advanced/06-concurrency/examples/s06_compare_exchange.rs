// Lesson section 6: compare_exchange loops

use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

// Hand out unique ids, but never past a limit.
fn next_id(counter: &AtomicU32, limit: u32) -> Option<u32> {
    let mut current = counter.load(Ordering::Relaxed);
    loop {
        if current >= limit {
            return None;
        }
        match counter.compare_exchange_weak(
            current,
            current + 1,
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(_) => return Some(current),
            Err(actual) => current = actual, // someone else won; retry
        }
    }
}

fn main() {
    let a = AtomicU32::new(5);
    assert_eq!(a.compare_exchange(5, 6, Ordering::SeqCst, Ordering::SeqCst), Ok(5));
    assert_eq!(a.compare_exchange(5, 7, Ordering::SeqCst, Ordering::SeqCst), Err(6));

    let counter = AtomicU32::new(0);
    let mut ids: Vec<u32> = thread::scope(|s| {
        let hs: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    while let Some(id) = next_id(&counter, 100) {
                        mine.push(id);
                    }
                    mine
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    ids.sort();
    assert_eq!(ids, (0..100).collect::<Vec<_>>());

    // The same thing with fetch_update.
    let c = AtomicU32::new(98);
    let take = || c.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |x| (x < 100).then_some(x + 1));
    assert_eq!(take(), Ok(98));
    assert_eq!(take(), Ok(99));
    assert_eq!(take(), Err(100));
    println!("ok");
}

// expect-stdout:
// ok
