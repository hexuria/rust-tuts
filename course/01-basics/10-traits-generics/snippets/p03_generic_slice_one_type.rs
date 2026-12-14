// Primer: Common misconceptions
// expect-error: E0308

trait Shape { fn area(&self) -> f64; }
struct Sq(f64);
struct Circ(f64);
impl Shape for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
impl Shape for Circ { fn area(&self) -> f64 { 3.0 * self.0 * self.0 } }

fn total<S: Shape>(shapes: &[S]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let t = total(&[Sq(1.0), Circ(1.0)]); // error[E0308]: mismatched types
    println!("{t}");
}
