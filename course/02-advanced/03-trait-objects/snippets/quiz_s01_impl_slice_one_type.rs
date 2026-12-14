// Lesson section 1: Static and dynamic dispatch
// expect-error: E0308

trait Shape { fn area(&self) -> f64; }
struct Circle { r: f64 }
struct Square { side: f64 }
impl Shape for Circle { fn area(&self) -> f64 { 3.0 * self.r * self.r } }
impl Shape for Square { fn area(&self) -> f64 { self.side * self.side } }

fn total(shapes: &[impl Shape]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let v = vec![Circle { r: 1.0 }, Square { side: 2.0 }];
    println!("{}", total(&v));
}
