// Lesson section 4: Rc and Weak: shared ownership by counting
// expect-error: E0277

use std::rc::Rc;
use std::thread;

fn main() {
    let r = Rc::new(1);
    thread::spawn(move || println!("{r}")).join().unwrap();
}
