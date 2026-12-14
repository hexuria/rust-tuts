// expect-error
// Lesson section 1: How macro_rules matching works

macro_rules! make_fn { ($n:ident) => { fn $n() -> i32 { 1 } }; }
make_fn!(one)
make_fn!{two}
fn main() { println!("{}", one() + two()); }
