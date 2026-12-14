// expect-error
// Lesson section 4: Recursion and tt munchers
// count_rec! recurses once per token, so 200 tokens exceed the default
// recursion_limit of 128. (count_slice! handles the same input.)

macro_rules! count_rec {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count_rec!($($tail)*) };
}
fn main() {
    let n = count_rec!(
        t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
        t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
        t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
        t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
        t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
    );
    println!("{n}");
}
