// Overview section 3: Trait objects and dispatch
#![allow(clippy::approx_constant)] // 3.14 on purpose: short output

use std::mem::size_of;

trait Shape { fn area(&self) -> f64; }
struct Circle(f64);
struct Square(f64);
impl Shape for Circle { fn area(&self) -> f64 { 3.14 * self.0 * self.0 } }
impl Shape for Square { fn area(&self) -> f64 { self.0 * self.0 } }

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    let total: f64 = shapes.iter().map(|s| s.area()).sum(); // one vtable call each
    println!("{total}");                                     // 7.140000000000001
    println!("{} {}", size_of::<&Square>(), size_of::<&dyn Shape>()); // 8 16
}

// expect-stdout:
// 7.140000000000001
// 8 16
