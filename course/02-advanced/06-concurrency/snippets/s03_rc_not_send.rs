// Lesson section 3: What the errors look like (Rc is not Send)
// expect-error: E0277

use std::rc::Rc;
use std::thread;

fn main() {
    let rc = Rc::new(5);
    let h = thread::spawn(move || {
        println!("{rc}");
    });
    h.join().unwrap();
}
