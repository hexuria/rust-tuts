// Lesson section 4: Guard lifetime is lock duration (edition 2024 `if let` rescoping)
// On edition 2024 the guard from the `if let` scrutinee is dropped before `else`.
// Compiled with `--edition 2021`, the same program prints `false` in the else branch.

use std::sync::Mutex;

fn main() {
    let m = Mutex::new(Some(1));
    if let None = *m.lock().unwrap() {
        println!("then branch");
    } else {
        println!("else branch, lock free: {}", m.try_lock().is_ok());
    }
    if let Some(x) = *m.lock().unwrap() {
        // The then branch still runs with the guard alive.
        println!("then branch with {x}, lock free: {}", m.try_lock().is_ok());
    }
}

// expect-stdout:
// else branch, lock free: true
// then branch with 1, lock free: false
