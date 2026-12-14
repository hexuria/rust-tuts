// Lesson section 1: Detached threads (quiz)

use std::thread;
use std::time::Duration;

fn main() {
    thread::spawn(|| {
        thread::sleep(Duration::from_millis(200));
        println!("background done");
    }); // JoinHandle dropped: the thread is detached
    println!("main done");
} // returning from main ends the process, killing the detached thread

// expect-stdout:
// main done
