// Lesson section 1: Items are order-independent and can nest

fn outer() -> i32 {
    fn helper(x: i32) -> i32 { x * 10 }   // private to outer
    const BASE: i32 = 2;                   // consts are items too
    helper(BASE) + later()                 // 21
}
fn later() -> i32 { 1 }                   // defined after use: fine

fn main() {
    println!("{}", outer());
}

// expect-stdout:
// 21
