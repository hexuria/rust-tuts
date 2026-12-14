// Lesson section 5: Building safe abstractions (the safe version does not compile)
// expect-error: E0499

fn split_at_mut(v: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = v.len();
    assert!(mid <= len);
    (&mut v[..mid], &mut v[mid..])
}

fn main() {
    let mut a = [1, 2, 3, 4];
    let (l, r) = split_at_mut(&mut a, 2);
    l[0] = 9;
    r[0] = 8;
}
