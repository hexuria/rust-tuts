// Lesson section 3: What the errors look like (quiz: Arc<RefCell<T>>)
// expect-error: E0277

use std::cell::RefCell;
use std::sync::Arc;
use std::thread;

fn main() {
    let shared = Arc::new(RefCell::new(vec![1]));
    let s2 = Arc::clone(&shared);
    thread::spawn(move || s2.borrow_mut().push(2)).join().unwrap();
}
