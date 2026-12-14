// Lesson section 3: Repetition

macro_rules! matrix {
    ($([$($x:expr),* $(,)?]),* $(,)?) => { vec![$(vec![$($x),*]),*] };
}
macro_rules! tag_all {
    ($($tag:ident: $($v:expr),+);+) => { vec![$($( (stringify!($tag), $v) ),+),+] };
}
fn main() {
    let m = matrix!([1, 2], [3, 4,],);
    assert_eq!(m, vec![vec![1, 2], vec![3, 4]]);
    let t = tag_all!(a: 1, 2; b: 3);
    assert_eq!(t, vec![("a", 1), ("a", 2), ("b", 3)]);
    println!("{m:?} {t:?}");
}

// expect-stdout:
// [[1, 2], [3, 4]] [("a", 1), ("a", 2), ("b", 3)]
