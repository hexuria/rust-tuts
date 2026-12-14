// Lesson section 2: Scoped threads (quiz: two threads mutate one variable)
// expect-error: E0499

use std::thread;

fn main() {
    let mut count = 0;
    thread::scope(|s| {
        s.spawn(|| count += 1);
        s.spawn(|| count += 1);
    });
    println!("{count}");
}
