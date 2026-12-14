// Lesson section 07: Box<dyn Error + Send + Sync> and downcasting

use std::error::Error;
use std::io;
use std::num::ParseIntError;
use std::thread;

type BoxError = Box<dyn Error + Send + Sync + 'static>;

fn parse_job(input: &str) -> Result<u32, BoxError> {
    if input.is_empty() {
        return Err("empty job".into()); // &str -> BoxError
    }
    if input == "io" {
        return Err(io::Error::new(io::ErrorKind::TimedOut, "worker timed out").into());
    }
    Ok(input.parse::<u32>()?) // ParseIntError -> BoxError
}

fn main() {
    // Send is what lets the error travel back from another thread.
    let handles: Vec<_> = ["7", "x", "io", ""]
        .into_iter()
        .map(|input| thread::spawn(move || parse_job(input)))
        .collect();

    for h in handles {
        match h.join().unwrap() {
            Ok(n) => println!("ok {n}"),
            Err(e) => {
                // downcast_ref asks: is the concrete type behind the box a T?
                if let Some(pe) = e.downcast_ref::<ParseIntError>() {
                    println!("bad number ({pe})");
                } else if let Some(ioe) = e.downcast_ref::<io::Error>() {
                    println!("io error, kind {:?}", ioe.kind());
                } else {
                    println!("other: {e}");
                }
            }
        }
    }

    // Box::downcast takes ownership and gives back the concrete box.
    let e: BoxError = io::Error::other("disk full").into();
    match e.downcast::<io::Error>() {
        Ok(ioe) => println!("owned io::Error, kind {:?}", ioe.kind()),
        Err(other) => println!("still boxed: {other}"),
    }
}

// expect-stdout:
// ok 7
// bad number (invalid digit found in string)
// io error, kind TimedOut
// other: empty job
// owned io::Error, kind Other
