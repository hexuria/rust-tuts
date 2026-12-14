// Lesson section 10: Recap cheat sheet

use std::sync::Mutex;

fn main() {
    let m = Mutex::new(vec![1]);
    match m.lock().unwrap().len() {
        0 => println!("empty"),
        n => println!("{n} locked={}", m.try_lock().is_err()),
    }
    let len = m.lock().unwrap().len();
    println!("{len} locked={}", m.try_lock().is_err());
}

// expect-stdout:
// 1 locked=true
// 1 locked=false
