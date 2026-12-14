// Lesson section 8: Pipelines and async actors

use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};

/// One pipeline stage: an actor that owns its input, transforms each item,
/// and forwards results through a bounded channel (capacity 4: backpressure).
fn stage<I, O, F>(input: Receiver<I>, mut f: F) -> (Receiver<O>, JoinHandle<()>)
where
    I: Send + 'static,
    O: Send + 'static,
    F: FnMut(I) -> Option<O> + Send + 'static,
{
    let (tx, rx) = mpsc::sync_channel(4);
    let handle = thread::spawn(move || {
        for item in input {
            if let Some(out) = f(item) {
                if tx.send(out).is_err() {
                    break; // downstream is gone: stop early
                }
            }
        }
        // `tx` drops here, which ends the next stage's loop
    });
    (rx, handle)
}

fn main() {
    let (source, input) = mpsc::sync_channel::<String>(4);

    let (numbers, h1) = stage(input, |s: String| s.trim().parse::<i64>().ok());
    let (squares, h2) = stage(numbers, |n: i64| Some(n * n));
    let mut seen = 0;
    let (labels, h3) = stage(squares, move |sq: i64| {
        seen += 1; // each stage may keep private state
        Some(format!("#{seen}: {sq}"))
    });

    let feeder = thread::spawn(move || {
        for line in ["3", " 4", "oops", "5", "-6"] {
            source.send(line.to_string()).unwrap();
        }
        // `source` drops here: shutdown cascades down the pipeline
    });

    let out: Vec<String> = labels.iter().collect();
    println!("{out:?}");
    for h in [feeder, h1, h2, h3] {
        h.join().unwrap();
    }
}

// expect-stdout:
// ["#1: 9", "#2: 16", "#3: 25", "#4: 36"]
