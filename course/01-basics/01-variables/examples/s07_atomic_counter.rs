// Lesson section 7: `const` vs `static`

use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);   // AtomicU32::new is a const fn

fn bump() -> u32 {
    COUNTER.fetch_add(1, Ordering::Relaxed) + 1    // no unsafe, no mut needed
}

static mut LEGACY: u32 = 0;
fn main() {
    bump(); bump();
    println!("{}", bump());          // 3
    // LEGACY += 1;                  // error[E0133]: use of mutable static is unsafe
    unsafe { LEGACY += 1; }          // compiles, but you own any data race
}

// expect-stdout:
// 3
