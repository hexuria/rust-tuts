// Lesson section 4: 'static: the bound versus the reference
// expect-error: E0310

use std::thread;

fn run_in_background<T: Send + std::fmt::Debug>(t: T) {
    thread::spawn(move || println!("{t:?}"));
}

fn main() {
    run_in_background(1);
}
