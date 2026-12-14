// Lesson section 6: Invalid orderings (quiz)
// expect-error

use std::sync::atomic::{AtomicBool, Ordering};

fn main() {
    let ready = AtomicBool::new(false);
    ready.store(true, Ordering::Acquire);
    println!("{}", ready.load(Ordering::SeqCst));
}
