// Lesson section 4: Lifecycle and shutdown

use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

enum Msg {
    Write(String),
    Shutdown,
}

#[derive(Clone)]
struct Journal {
    tx: Sender<Msg>,
}

impl Journal {
    fn spawn() -> (Journal, JoinHandle<Vec<String>>) {
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut lines = Vec::new();
            for msg in rx {
                match msg {
                    Msg::Write(line) => lines.push(line),
                    Msg::Shutdown => break, // stop even if other handles exist
                }
            }
            lines // the final state goes back through join
        });
        (Journal { tx }, worker)
    }

    fn write(&self, line: &str) -> bool {
        self.tx.send(Msg::Write(line.to_string())).is_ok()
    }

    fn shutdown(&self) {
        let _ = self.tx.send(Msg::Shutdown);
    }
}

fn main() {
    let (journal, worker) = Journal::spawn();
    let other = journal.clone(); // a second handle keeps the mailbox open

    journal.write("boot");
    other.write("ready");
    journal.shutdown();

    let lines = worker.join().unwrap(); // returns: Shutdown ended the loop
    println!("{lines:?}");

    // The actor's Receiver is gone, so every handle now fails to send.
    println!("write after shutdown: {}", other.write("late"));
}

// expect-stdout:
// ["boot", "ready"]
// write after shutdown: false
