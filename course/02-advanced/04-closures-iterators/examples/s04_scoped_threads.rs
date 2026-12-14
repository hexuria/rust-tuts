// Lesson section 4: move closures

use std::thread;

fn main() {
    let mut v = vec![1, 2, 3];
    let total = thread::scope(|s| {
        let h = s.spawn(|| v.iter().sum::<i32>()); // borrows `v`, no move
        h.join().unwrap()
    });
    v.push(total);
    assert_eq!(v, [1, 2, 3, 6]);
}
