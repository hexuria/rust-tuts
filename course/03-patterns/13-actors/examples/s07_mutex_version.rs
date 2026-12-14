// Lesson section 7: Actor or Arc<Mutex<T>>, and the pitfalls
// The Tally of section 2 as shared state behind a lock: shorter, and fine here.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone, Default)]
pub struct Tally {
    counts: Arc<Mutex<BTreeMap<String, u32>>>,
}

impl Tally {
    pub fn record(&self, word: &str) {
        *self.counts.lock().unwrap().entry(word.to_string()).or_default() += 1;
    }

    pub fn top(&self, n: usize) -> Vec<(String, u32)> {
        let counts = self.counts.lock().unwrap();
        let mut top: Vec<_> = counts.iter().map(|(w, c)| (w.clone(), *c)).collect();
        top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        top.truncate(n);
        top
    }
}

fn main() {
    let tally = Tally::default();
    let workers: Vec<_> = ["the cat sat", "the dog sat", "the end"]
        .iter()
        .map(|line| {
            let tally = tally.clone();
            thread::spawn(move || line.split_whitespace().for_each(|w| tally.record(w)))
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    println!("{:?}", tally.top(2));
}

// expect-stdout:
// [("the", 3), ("sat", 2)]
