// Lesson section 6: Channels as observers
// The same hub with subscriber threads.
// Deterministic: each worker sums all four values, whatever the timing.

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[derive(Default)]
struct Hub {
    subscribers: Vec<Sender<u32>>,
}

impl Hub {
    fn subscribe(&mut self) -> Receiver<u32> {
        let (tx, rx) = mpsc::channel();
        self.subscribers.push(tx);
        rx
    }
    fn publish(&mut self, v: u32) {
        self.subscribers.retain(|tx| tx.send(v).is_ok());
    }
}

fn main() {
    let mut hub = Hub::default();
    let workers: Vec<_> = (1..=3)
        .map(|k| {
            let rx = hub.subscribe();
            thread::spawn(move || rx.iter().map(|v| v * k).sum::<u32>())
        })
        .collect();

    for v in 1..=4 {
        hub.publish(v);
    }
    drop(hub); // drops every Sender, so each rx.iter() ends

    let totals: Vec<u32> = workers.into_iter().map(|w| w.join().unwrap()).collect();
    println!("{totals:?}"); // [10, 20, 30]
}

// expect-stdout:
// [10, 20, 30]
