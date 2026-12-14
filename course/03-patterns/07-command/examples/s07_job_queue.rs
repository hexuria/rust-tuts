// Lesson section 7: Commands across threads
// A channel of boxed FnOnce + Send + 'static jobs.
// Deterministic: one worker runs the jobs in queue order and sends the results in that order.

use std::sync::mpsc;
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

fn main() {
    let (tx, rx) = mpsc::channel::<Job>();

    let worker = thread::spawn(move || {
        let mut done = 0;
        for job in rx {
            // ends when every Sender is dropped
            job();
            done += 1;
        }
        done
    });

    let (result_tx, result_rx) = mpsc::channel::<(usize, u64)>();
    for i in 0..3 {
        let result_tx = result_tx.clone();
        let job: Job = Box::new(move || {
            let sum: u64 = (1..=10u64.pow(i as u32)).sum();
            result_tx.send((i, sum)).unwrap(); // the job carries its own reply channel
        });
        tx.send(job).unwrap();
    }
    drop(tx); // close the queue, or the worker waits forever
    drop(result_tx);

    for (i, sum) in result_rx {
        println!("job {i}: {sum}");
    }
    println!("worker ran {} jobs", worker.join().unwrap());
}

// expect-stdout:
// job 0: 1
// job 1: 55
// job 2: 5050
// worker ran 3 jobs
