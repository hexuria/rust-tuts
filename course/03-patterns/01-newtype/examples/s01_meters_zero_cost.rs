// Lesson section 1: What a newtype is, and what it costs

use std::mem::size_of;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

fn main() {
    let d = Meters(42.5);
    let Meters(raw) = d; // destructuring works like any tuple struct
    println!("{} {}", d.0, raw); // 42.5 42.5
    println!("{} {}", size_of::<Meters>(), size_of::<f64>()); // 8 8
    println!("{}", size_of::<Option<Meters>>() == size_of::<Option<f64>>()); // true
}

// expect-stdout:
// 42.5 42.5
// 8 8
// true
