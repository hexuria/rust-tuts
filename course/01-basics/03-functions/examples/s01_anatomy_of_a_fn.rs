// Lesson section 1: Anatomy of a function

fn add(a: i32, b: i32) -> i32 {
    a + b                         // tail expression: the return value
}

fn greet(name: &str) {           // same as -> ()
    println!("hello, {name}");
}

// Parameters are irrefutable patterns, so you can destructure in place.
fn swap((a, b): (i32, i32)) -> (i32, i32) {
    (b, a)
}

// `mut` on a parameter makes the local binding mutable; callers don't care.
fn bump(mut n: u32) -> u32 { n += 1; n }

// `_name` silences the unused-variable warning but keeps the slot.
fn area(_unit: u8, w: u32, h: u32) -> u32 { w * h }

fn main() {
    println!("{}", add(2, 3));          // 5
    let r: () = greet("Ferris");     // hello, Ferris  (r is ())
    println!("{:?}", swap((1, 2)));   // (2, 1)
    println!("{}", bump(1));          // 2
    println!("{}", area(0, 3, 4));    // 12
}

// expect-stdout:
// 5
// hello, Ferris
// (2, 1)
// 2
// 12
