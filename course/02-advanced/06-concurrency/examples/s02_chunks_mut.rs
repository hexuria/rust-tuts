// Lesson section 2: Splitting a slice across threads

use std::thread;

fn main() {
    let mut data: Vec<u64> = (1..=10).collect();

    thread::scope(|s| {
        for chunk in data.chunks_mut(3) {
            s.spawn(move || {
                for x in chunk {
                    *x *= *x;
                }
            });
        }
    });

    println!("{data:?}");
    assert_eq!(data, [1, 4, 9, 16, 25, 36, 49, 64, 81, 100]);
}

// expect-stdout:
// [1, 4, 9, 16, 25, 36, 49, 64, 81, 100]
