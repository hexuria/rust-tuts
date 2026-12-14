// Lesson section 1: What an actor is
// The actor owns its state: the spawning thread cannot touch it afterwards.
// expect-error: E0382

use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<u32>();
    let mut scores = Vec::new();
    let actor = thread::spawn(move || {
        for s in rx {
            scores.push(s);
        }
        scores.len()
    });
    scores.push(0);
    tx.send(7).unwrap();
    drop(tx);
    println!("{}", actor.join().unwrap());
}
