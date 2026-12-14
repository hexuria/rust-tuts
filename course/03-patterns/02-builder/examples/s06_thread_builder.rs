// Lesson section 6: Builders in std

use std::thread;

fn main() {
    let handle = thread::Builder::new()
        .name("worker-1".into())
        .stack_size(64 * 1024)
        .spawn(|| thread::current().name().map(str::to_owned))
        .expect("failed to spawn thread");
    println!("{:?}", handle.join().unwrap());
}

// expect-stdout:
// Some("worker-1")
