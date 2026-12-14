// Lesson section 4: Guard lifetime is lock duration (quiz: guard in a match scrutinee)

use std::sync::Mutex;

fn main() {
    let m = Mutex::new(vec![1, 2, 3]);
    match m.lock().unwrap().pop() {
        Some(x) => println!("popped {x}, lock free: {}", m.try_lock().is_ok()),
        None => {}
    }
}

// expect-stdout:
// popped 3, lock free: false
