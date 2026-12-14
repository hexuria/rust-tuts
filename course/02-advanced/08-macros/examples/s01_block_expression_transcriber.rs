// Lesson section 1: How macro_rules matching works

macro_rules! two_stmts { () => {{ let a = 1; a + 1 }}; }
fn main() {
    let x = two_stmts!();
    assert_eq!(x, 2);
    println!("{x}");
}

// expect-stdout:
// 2
