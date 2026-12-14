// Lesson section 3: What the errors look like (a !Sync type inside Arc)
// expect-error: E0277

use std::cell::Cell;
use std::sync::Arc;
use std::thread;

fn main() {
    let shared = Arc::new(Cell::new(1));
    thread::spawn(move || shared.set(2)).join().unwrap();
}
