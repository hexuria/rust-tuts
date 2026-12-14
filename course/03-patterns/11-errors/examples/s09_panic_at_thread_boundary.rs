// Lesson section 09: Backtraces and the panic policy

use std::thread;

fn average(xs: &[u32]) -> u32 {
    // A caller passing an empty slice is a bug in the caller: panic.
    assert!(!xs.is_empty(), "average of an empty slice");
    xs.iter().sum::<u32>() / xs.len() as u32
}

fn main() {
    let inputs: Vec<Vec<u32>> = vec![vec![2, 4, 6], vec![]];
    let handles: Vec<_> = inputs
        .into_iter()
        .map(|xs| thread::spawn(move || average(&xs)))
        .collect();

    // A panic ends only its own thread; join() turns it into an Err value.
    for (i, h) in handles.into_iter().enumerate() {
        match h.join() {
            Ok(avg) => println!("job {i}: {avg}"),
            Err(payload) => {
                let msg = payload
                    .downcast_ref::<&str>()
                    .copied()
                    .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
                    .unwrap_or("<non-string panic payload>");
                println!("job {i} panicked: {msg}");
            }
        }
    }
}

// expect-stdout:
// job 0: 4
// job 1 panicked: average of an empty slice
