// expect-error
// Lesson section 1: How macro_rules matching works
// A transcriber that emits two statements, used in expression position.

macro_rules! two_stmts { () => { let a = 1; a + 1 }; }
fn main() {
    let x = two_stmts!();
    println!("{x}");
}
