// Lesson section 3: Repetition

macro_rules! count_rec {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count_rec!($($tail)*) };
}
macro_rules! replace_expr { ($_t:tt $sub:expr) => { $sub }; }
macro_rules! count_slice {
    ($($t:tt)*) => { <[()]>::len(&[$(replace_expr!($t ())),*]) };
}
const N: usize = count_slice!(a b c d);
fn main() {
    assert_eq!(count_rec!(a b c), 3);
    assert_eq!(count_slice!(a b c d e), 5);
    assert_eq!(N, 4);
    let arr = [0u8; count_slice!(x y)];
    assert_eq!(arr.len(), 2);
}
