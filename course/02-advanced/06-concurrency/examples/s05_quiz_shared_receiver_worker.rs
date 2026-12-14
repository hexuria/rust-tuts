// Lesson section 5: Sharing a receiver (quiz: worker loop)

use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

type Job = Box<dyn FnOnce() + Send + 'static>;

fn worker(receiver: Arc<Mutex<Receiver<Job>>>) {
    while let Ok(job) = receiver.lock().unwrap().recv() {
        job();
    }
}

// Added so the example runs: one worker, two jobs, then the channel closes.
fn main() {
    let (tx, rx) = std::sync::mpsc::channel::<Job>();
    tx.send(Box::new(|| println!("job 1"))).unwrap();
    tx.send(Box::new(|| println!("job 2"))).unwrap();
    drop(tx);
    worker(Arc::new(Mutex::new(rx)));
}

// expect-stdout:
// job 1
// job 2
