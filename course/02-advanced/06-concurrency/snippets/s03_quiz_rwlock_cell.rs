// Lesson section 3: What the errors look like (quiz: Mutex vs RwLock of Cell)
// expect-error: E0277

use std::cell::Cell;
use std::sync::{Mutex, RwLock};

fn assert_sync<T: Sync>() {}

fn main() {
    assert_sync::<Mutex<Cell<i32>>>();  // line A
    assert_sync::<RwLock<Cell<i32>>>(); // line B
}
