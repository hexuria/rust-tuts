// Lesson section 3: Guards: a lifetime that is also a permission
// expect-error

use std::sync::Mutex;

fn main() {
    let m = Mutex::new(1);
    let _ = m.lock().unwrap();
    println!("{}", m.try_lock().is_ok());
}
