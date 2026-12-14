// Lesson section 2: Splitting a slice across threads (scope returns the closure's value)

use std::thread;

fn main() {
    let nums = [3, 1, 4, 1, 5, 9, 2, 6];
    let (left, right) = nums.split_at(nums.len() / 2);

    let (a, b) = thread::scope(|s| {
        let h1 = s.spawn(|| left.iter().sum::<i32>());
        let h2 = s.spawn(|| right.iter().sum::<i32>());
        (h1.join().unwrap(), h2.join().unwrap())
    });

    println!("{a} + {b} = {}", a + b);
    assert_eq!(a + b, 31);
}

// expect-stdout:
// 9 + 22 = 31
