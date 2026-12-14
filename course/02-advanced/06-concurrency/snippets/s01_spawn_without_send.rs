// Lesson section 1: Threads, spawn and join (the `my_spawn` wrapper with `Send` removed from `T`)
// expect-error: E0277

use std::thread::{self, JoinHandle};

fn my_spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: 'static, // `Send` removed: `T` cannot be sent between threads safely
{
    thread::spawn(f)
}

fn main() {
    let _ = my_spawn(|| 1);
}
