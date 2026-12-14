// Lesson section 4: move closures

fn main() {
    let mut n = 0;
    let mut inc = move || {
        n += 1;
        n
    };
    assert_eq!(inc(), 1);
    assert_eq!(inc(), 2);
    println!("outer n = {n}");
}

// expect-stdout:
// outer n = 0
