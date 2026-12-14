// Lesson section 8: Collecting, folding and performance

fn main() {
    let v = [1u8, 2, 3];
    let total = v.iter().fold(0u32, |acc, &x| acc + x as u32); // widen while folding
    assert_eq!(total, 6);

    // try_fold stops at the first None (or Err)
    let ok = [100u8, 100, 50].iter().try_fold(0u8, |acc, &x| acc.checked_add(x));
    assert_eq!(ok, Some(250));
    let overflow = [100u8, 100, 100].iter().try_fold(0u8, |acc, &x| acc.checked_add(x));
    assert_eq!(overflow, None);

    // reduce has no initial value and returns None on empty input
    assert_eq!([3, 9, 4].into_iter().reduce(i32::max), Some(9));
}
