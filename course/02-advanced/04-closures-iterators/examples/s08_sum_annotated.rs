// Lesson section 8: Collecting, folding and performance

fn main() {
    let v = vec![1, 2, 3];
    let a: i32 = v.iter().sum();
    let b = v.iter().sum::<i32>();
    let c: i64 = v.iter().map(|&x| x as i64).product();
    assert_eq!((a, b, c), (6, 6, 6));
}
