// Overview section 6: Fearless concurrency (quiz)
// expect-error: E0277
// `Rc` is not `Send`, and `thread::spawn` needs a `Send` closure.

use std::rc::Rc;
use std::thread;

fn main() {
    let rc = Rc::new(5);
    let h = thread::spawn(move || println!("{rc}"));
    h.join().unwrap();
}
