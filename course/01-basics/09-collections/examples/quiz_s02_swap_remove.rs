// Lesson section 2 quiz: remove vs swap_remove

fn main() {
    let mut a = vec![1, 2, 3, 4, 5];
    let mut b = a.clone();
    a.remove(0);
    b.swap_remove(0);
    println!("{a:?} {b:?}");
}

// expect-stdout:
// [2, 3, 4, 5] [5, 2, 3, 4]
