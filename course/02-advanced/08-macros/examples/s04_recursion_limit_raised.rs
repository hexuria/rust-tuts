// Lesson section 4: Recursion and tt munchers
// With #![recursion_limit = "256"], count_rec! handles the 200 tokens that
// fail in snippets/s04_count_rec_recursion_limit.rs. count_slice! needs no
// higher limit at all.
#![recursion_limit = "256"]

macro_rules! count_rec {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count_rec!($($tail)*) };
}
macro_rules! replace_expr { ($_t:tt $sub:expr) => { $sub }; }
macro_rules! count_slice {
    ($($t:tt)*) => { <[()]>::len(&[$(replace_expr!($t ())),*]) };
}
macro_rules! two_hundred {
    ($m:ident) => {
        $m!(
            t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
            t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
            t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
            t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
            t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
        )
    };
}
fn main() {
    println!("{} {}", two_hundred!(count_rec), two_hundred!(count_slice));
}

// expect-stdout:
// 200 200
