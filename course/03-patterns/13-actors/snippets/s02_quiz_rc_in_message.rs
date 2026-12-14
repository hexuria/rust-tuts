// Lesson section 2: Messages and the handle
// Quiz: a message type holding Rc is not Send, so the actor cannot be spawned.
// expect-error: E0277

use std::rc::Rc;
use std::sync::mpsc;
use std::thread;

enum Msg {
    Greet(Rc<str>),
}

fn main() {
    let (tx, rx) = mpsc::channel::<Msg>();
    let actor = thread::spawn(move || {
        for msg in rx {
            match msg {
                Msg::Greet(name) => println!("hello {name}"),
            }
        }
    });
    tx.send(Msg::Greet(Rc::from("ferris"))).unwrap();
    drop(tx);
    actor.join().unwrap();
}
