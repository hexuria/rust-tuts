// Lesson section 6: keep main tiny and print the Display form yourself

use std::error::Error;

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> { /* real work with ? */ Ok(()) }
