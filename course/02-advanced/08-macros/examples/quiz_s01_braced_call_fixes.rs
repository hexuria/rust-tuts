// Lesson section 1: How macro_rules matching works
// The two fixes from the quiz answer: parentheses, or an extra pair of parentheses.

macro_rules! two { () => { 2 } }
fn f() -> i32 { two!() - 1 }
fn g() -> i32 { (two!{}) - 1 }
fn main() {
    println!("{} {}", f(), g());
}

// expect-stdout:
// 1 1
