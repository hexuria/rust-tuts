// Lesson section 1: How macro_rules matching works
// `struct` cannot begin an expression, so the `expr` rule is rejected before
// any parsing and the `(struct)` rule matches. Compare snippets/s01_no_backtracking.rs.

macro_rules! m {
    ($e:expr) => { "expr" };
    (struct) => { "keyword" };
}
fn main() {
    println!("{}", m!(struct));
}

// expect-stdout:
// keyword
