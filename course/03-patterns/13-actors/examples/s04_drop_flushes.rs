// Lesson section 4: Lifecycle and shutdown
// An owner type whose Drop sends Shutdown and joins, so queued work is never lost.

use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

enum Msg {
    Save(u32),
    Shutdown,
}

struct Saver {
    tx: Sender<Msg>,
    worker: Option<JoinHandle<()>>, // Option so Drop can take it out
}

impl Saver {
    fn spawn(done: Sender<String>) -> Saver {
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut saved = Vec::new();
            for msg in rx {
                match msg {
                    Msg::Save(n) => saved.push(n),
                    Msg::Shutdown => break,
                }
            }
            done.send(format!("flushed {saved:?}")).unwrap();
        });
        Saver { tx, worker: Some(worker) }
    }

    fn save(&self, n: u32) {
        self.tx.send(Msg::Save(n)).unwrap();
    }
}

impl Drop for Saver {
    fn drop(&mut self) {
        let _ = self.tx.send(Msg::Shutdown); // queued after every Save
        if let Some(worker) = self.worker.take() {
            let _ = worker.join(); // wait for the flush; ignore a panic here
        }
    }
}

fn main() {
    let (done_tx, done_rx) = mpsc::channel();
    {
        let saver = Saver::spawn(done_tx);
        for n in 1..=3 {
            saver.save(n);
        }
    } // Drop: Shutdown, then join
    println!("{}", done_rx.recv().unwrap());
}

// expect-stdout:
// flushed [1, 2, 3]
