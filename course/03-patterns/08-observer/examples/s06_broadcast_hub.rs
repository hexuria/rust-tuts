// Lesson section 6: Channels as observers
// Broadcasting with std: one Sender per subscriber, pruned on send errors.

use std::sync::mpsc::{self, Receiver, Sender};

#[derive(Debug, Clone)]
struct Tick(u32);

#[derive(Default)]
struct Hub {
    subscribers: Vec<Sender<Tick>>,
}

impl Hub {
    fn subscribe(&mut self) -> Receiver<Tick> {
        let (tx, rx) = mpsc::channel();
        self.subscribers.push(tx);
        rx
    }
    /// Sends to every live subscriber, drops dead ones, returns how many got it.
    fn publish(&mut self, t: Tick) -> usize {
        self.subscribers.retain(|tx| tx.send(t.clone()).is_ok());
        self.subscribers.len()
    }
}

fn main() {
    let mut hub = Hub::default();
    let a = hub.subscribe();
    let b = hub.subscribe();
    println!("delivered to {}", hub.publish(Tick(1)));
    drop(b);
    println!("delivered to {}", hub.publish(Tick(2)));
    let got: Vec<u32> = a.try_iter().map(|t| t.0).collect();
    println!("a got {got:?}");
}

// expect-stdout:
// delivered to 2
// delivered to 1
// a got [1, 2]
