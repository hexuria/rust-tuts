// Lesson section 5: Sharing a receiver (Receiver is not Sync, so Arc<Receiver<T>> is not Send)
// expect-error: E0277

use std::sync::{Arc, mpsc};
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();
    let rx = Arc::new(rx);
    let rx2 = Arc::clone(&rx);
    let h = thread::spawn(move || rx2.recv().ok());
    tx.send(1).unwrap();
    h.join().unwrap();
}
