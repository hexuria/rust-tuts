// Lesson section 2: Scoped threads (borrowing locals without Arc)

use std::thread;

fn main() {
    let words = vec!["alpha", "beta", "gamma"];
    let mut total = 0;

    thread::scope(|s| {
        s.spawn(|| {
            println!("first word: {}", words[0]);
        });
        s.spawn(|| {
            total = words.iter().map(|w| w.len()).sum();
        });
    });

    println!("total = {total}");
    assert_eq!(total, 14);
    println!("{words:?}");
}

// expect-stdout:
// first word: alpha
// total = 14
// ["alpha", "beta", "gamma"]
