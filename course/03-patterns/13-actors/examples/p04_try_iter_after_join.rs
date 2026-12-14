// Primer: Before the exercises
// expect-stdout:
// true [10, 20]
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<i64>();
    let worker = thread::spawn(move || {
        for job in [1, 2, -3, 4] {
            assert!(job >= 0, "negative job {job}");
            tx.send(job * 10).unwrap();
        }
    });

    // join waits for the thread to end, normally or by panic. Every send the
    // thread made before that point is already in the channel.
    let crashed = worker.join().is_err();

    // try_iter takes what is queued now and never blocks.
    let got: Vec<i64> = rx.try_iter().collect();
    println!("{crashed} {got:?}"); // true [10, 20]
}
