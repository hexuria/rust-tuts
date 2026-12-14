// Lesson section 4: Dyn compatibility
// expect-error: E0038

#[derive(Clone)]
struct Circle;

trait Shape: Clone {
    fn area(&self) -> f64;
}
impl Shape for Circle {
    fn area(&self) -> f64 { 3.0 }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle)];
    let _copy = shapes.clone();
}
