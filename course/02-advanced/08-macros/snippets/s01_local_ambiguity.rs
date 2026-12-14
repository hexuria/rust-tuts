// expect-error
// Lesson section 1: How macro_rules matching works

macro_rules! last {
    ($($i:ident)* $j:ident) => { stringify!($j) };
}
fn main() {
    println!("{}", last!(a b c));
}
