// Lesson section 1: What an actor is
// Quiz: non-Send state is fine if it is created on the actor thread and never leaves it.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<String>();
    let actor = thread::spawn(move || {
        let log = Rc::new(RefCell::new(Vec::new())); // created on the actor thread
        let writer = Rc::clone(&log);
        for line in rx {
            writer.borrow_mut().push(line);
        }
        log.borrow().len()
    });
    tx.send("a".to_string()).unwrap();
    tx.send("b".to_string()).unwrap();
    drop(tx);
    println!("{}", actor.join().unwrap());
}

// expect-stdout:
// 2
