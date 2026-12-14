// Lesson section 2: Capture modes and disjoint fields

fn main() {
    let mut v = vec![1];
    let r = &mut v;
    let mut push = || r.push(2);
    push();
    push();
    assert_eq!(v, [1, 2, 2]);
}
