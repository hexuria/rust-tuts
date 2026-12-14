// Lesson section 4: References to static mut are denied (the alternatives)

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

static mut RAW: u32 = 0;
static HITS: AtomicU32 = AtomicU32::new(0);
static LOG: Mutex<Vec<&str>> = Mutex::new(Vec::new());

fn main() {
    // Raw pointer access to a static mut: no reference is created.
    let p = &raw mut RAW;
    // SAFETY: single-threaded, and no reference to RAW exists anywhere.
    unsafe { *p += 1 };
    // SAFETY: as above.
    let v = unsafe { *p };

    // Usually better: no unsafe at all.
    HITS.fetch_add(1, Ordering::Relaxed);
    LOG.lock().unwrap().push("start");
    println!("{v} {} {}", HITS.load(Ordering::Relaxed), LOG.lock().unwrap().len());
}

// expect-stdout:
// 1 1 1
