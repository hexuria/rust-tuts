// Lesson section 6: The Iterator trait and laziness

fn main() {
    let mut it = [1, 2, 3, 4, 1].into_iter();
    let small: Vec<i32> = it.by_ref().take_while(|&x| x < 3).collect();
    let rest: Vec<i32> = it.collect();
    assert_eq!(small, [1, 2]);
    println!("{rest:?}");
}

// expect-stdout:
// [4, 1]
