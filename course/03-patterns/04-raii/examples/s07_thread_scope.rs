// Lesson section 7: Leaks are safe, so Drop is not a guarantee

fn main() {
    let mut data = vec![1, 2, 3, 4];
    let (left, right) = data.split_at_mut(2);
    std::thread::scope(|s| {
        s.spawn(|| left.iter_mut().for_each(|x| *x *= 10));
        s.spawn(|| right.iter_mut().for_each(|x| *x += 1));
    }); // both threads joined here, no matter what
    println!("{data:?}"); // [10, 20, 4, 5]
}

// expect-stdout:
// [10, 20, 4, 5]
