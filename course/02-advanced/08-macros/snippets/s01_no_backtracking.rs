// expect-error
// Lesson section 1: How macro_rules matching works

macro_rules! m {
    ($e:expr) => { "expr" };
    (match) => { "keyword" };
}
fn main() {
    println!("{}", m!(match));
}
