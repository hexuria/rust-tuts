// Lesson section 7: Commands across threads
// A job borrowing a local breaks 'static: E0597.
// expect-error: E0597

use std::sync::mpsc;
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

fn main() {
    let (tx, rx) = mpsc::channel::<Job>();
    let worker = thread::spawn(move || {
        for job in rx {
            job();
        }
    });
    let name = String::from("report.txt");
    let r = &name;
    tx.send(Box::new(move || println!("saving {r}"))).unwrap();
    drop(tx);
    worker.join().unwrap();
}
