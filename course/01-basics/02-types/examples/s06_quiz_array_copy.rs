// Lesson section 6: Tuples, unit, arrays and slices (quiz)

fn main() {
    let mut a = [1, 2, 3];
    let b = a;
    a[0] = 99;
    println!("{a:?} {b:?}");
}

// expect-stdout:
// [99, 2, 3] [1, 2, 3]
