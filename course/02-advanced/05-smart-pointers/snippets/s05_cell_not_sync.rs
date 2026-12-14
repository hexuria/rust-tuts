// Lesson section 5: Cell: mutation without references
// expect-error: E0277

use std::cell::Cell;
use std::thread;

fn main() {
    let c = Cell::new(1);
    thread::scope(|s| {
        s.spawn(|| c.set(2));
    });
}
