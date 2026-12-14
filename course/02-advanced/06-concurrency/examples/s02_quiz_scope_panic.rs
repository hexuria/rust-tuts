// Lesson section 2: Panics inside a scope (quiz)
// expect: panic

use std::thread;

fn main() {
    let status = thread::scope(|s| {
        s.spawn(|| panic!("worker failed"));
        s.spawn(|| 2 + 2);
        "done"
    });
    println!("{status}");
}
