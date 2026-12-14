// Overview lesson 13: Actors and message passing (exercise solution)

use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

enum Msg { Push(i32), Pop(Sender<Option<i32>>) }

#[derive(Clone)]
struct Stack { tx: Sender<Msg> }

impl Stack {
    fn spawn() -> (Stack, JoinHandle<Vec<i32>>) {
        let (tx, rx) = mpsc::channel();
        let actor = thread::spawn(move || {
            let mut items = Vec::new();
            for msg in rx {
                match msg {
                    Msg::Push(n) => items.push(n),
                    Msg::Pop(reply) => { let _ = reply.send(items.pop()); }
                }
            }
            items // returned once every handle is dropped
        });
        (Stack { tx }, actor)
    }
    fn push(&self, n: i32) { self.tx.send(Msg::Push(n)).unwrap(); }
    fn pop(&self) -> Option<i32> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx.send(Msg::Pop(reply_tx)).unwrap();
        reply_rx.recv().unwrap()
    }
}

fn main() {
    let (stack, actor) = Stack::spawn();
    let other = stack.clone();
    stack.push(1);
    stack.push(2);
    other.push(3);
    assert_eq!(other.pop(), Some(3));
    drop(stack);
    drop(other); // the last handle: the actor's loop ends
    assert_eq!(actor.join().unwrap(), vec![1, 2]);
    println!("ok");
}

// expect-stdout:
// ok
