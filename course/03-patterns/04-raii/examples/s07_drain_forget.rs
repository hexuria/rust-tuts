// Lesson section 7: Leaks are safe, so Drop is not a guarantee

fn main() {
    let mut v = vec![1, 2, 3, 4, 5];
    std::mem::forget(v.drain(1..3));
    println!("{v:?}"); // [1] on rustc 1.97
}

// expect-stdout:
// [1]
