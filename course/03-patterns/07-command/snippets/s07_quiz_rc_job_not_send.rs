// Lesson section 7: Commands across threads
// Quiz: a job capturing Rc<RefCell> is not Send: E0277.
// expect-error: E0277

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

fn main() {
    let (tx, rx) = mpsc::channel::<Job>();
    let worker = thread::spawn(move || {
        for job in rx {
            job();
        }
    });
    let hits = Rc::new(RefCell::new(0));
    let h = Rc::clone(&hits);
    tx.send(Box::new(move || *h.borrow_mut() += 1)).unwrap();
    drop(tx);
    worker.join().unwrap();
    println!("{}", hits.borrow());
}
