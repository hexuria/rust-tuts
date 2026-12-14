// expect-error: E0308
// Lesson section 1: How macro_rules matching works

macro_rules! two { () => { 2 } }
fn f() -> i32 { two!{} - 1 }
