// Lesson section 2: Messages and the handle

use std::collections::BTreeMap;
use std::sync::mpsc::{self, Sender};
use std::thread;

// Private: callers never see the message type or the channel.
enum Msg {
    Record(String),
    Top(usize, Sender<Vec<(String, u32)>>),
}

#[derive(Clone)]
pub struct Tally {
    tx: Sender<Msg>,
}

impl Tally {
    pub fn spawn() -> Tally {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut counts: BTreeMap<String, u32> = BTreeMap::new();
            for msg in rx {
                match msg {
                    Msg::Record(word) => *counts.entry(word).or_default() += 1,
                    Msg::Top(n, reply) => {
                        let mut top: Vec<_> = counts.iter().map(|(w, c)| (w.clone(), *c)).collect();
                        top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                        top.truncate(n);
                        let _ = reply.send(top);
                    }
                }
            }
        });
        Tally { tx }
    }

    /// Tell: queue the word and return at once.
    pub fn record(&self, word: &str) {
        self.tx.send(Msg::Record(word.to_string())).expect("tally actor stopped");
    }

    /// Ask: send a reply channel along and wait for the answer.
    pub fn top(&self, n: usize) -> Vec<(String, u32)> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx.send(Msg::Top(n, reply_tx)).expect("tally actor stopped");
        reply_rx.recv().expect("tally actor stopped")
    }
}

fn main() {
    let tally = Tally::spawn();
    let lines = ["the cat sat", "the dog sat", "the end"];
    let workers: Vec<_> = lines
        .iter()
        .map(|line| {
            let tally = tally.clone(); // a cheap clone of the Sender
            let line = line.to_string();
            thread::spawn(move || {
                for word in line.split_whitespace() {
                    tally.record(word);
                }
            })
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    println!("{:?}", tally.top(2));
}

// expect-stdout:
// [("the", 3), ("sat", 2)]
