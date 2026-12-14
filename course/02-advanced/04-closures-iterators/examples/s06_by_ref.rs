// Lesson section 6: The Iterator trait and laziness

fn main() {
    let mut it = 1..=5;
    let first: Vec<i32> = it.by_ref().take(2).collect();
    let tail: Vec<i32> = it.collect();
    assert_eq!(first, [1, 2]);
    assert_eq!(tail, [3, 4, 5]);
}
