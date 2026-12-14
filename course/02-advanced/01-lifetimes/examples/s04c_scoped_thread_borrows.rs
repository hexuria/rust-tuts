// Lesson section 4: 'static: the bound versus the reference

use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let total = thread::scope(|s| {
        let h = s.spawn(|| v.iter().sum::<i32>()); // borrows v: fine here
        h.join().unwrap()
    });
    println!("{v:?} {total}");
}

// expect-stdout:
// [1, 2, 3] 6
