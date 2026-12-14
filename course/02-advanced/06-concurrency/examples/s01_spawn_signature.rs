// Lesson section 1: Threads, spawn and join (a wrapper with the same bounds as `thread::spawn`)

use std::thread::{self, JoinHandle};

fn my_spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    thread::spawn(f)
}

// Added so the example runs: the wrapper behaves exactly like `thread::spawn`.
fn main() {
    let h = my_spawn(|| 6 * 7);
    println!("{}", h.join().unwrap());
}

// expect-stdout:
// 42
