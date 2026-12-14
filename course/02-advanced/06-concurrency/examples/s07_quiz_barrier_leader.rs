// Lesson section 7: Barrier: everyone arrives before anyone continues (quiz)

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Barrier;
use std::thread;

fn main() {
    let n = 4;
    let barrier = Barrier::new(n);
    let phase1_done = AtomicUsize::new(0);

    let leaders: usize = thread::scope(|s| {
        let hs: Vec<_> = (0..n)
            .map(|_| {
                s.spawn(|| {
                    phase1_done.fetch_add(1, Ordering::Relaxed);
                    let res = barrier.wait(); // nobody passes until all n arrive
                    assert_eq!(phase1_done.load(Ordering::Relaxed), n);
                    res.is_leader() as usize
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).sum()
    });
    println!("leaders: {leaders}");
    assert_eq!(leaders, 1);
}

// expect-stdout:
// leaders: 1
