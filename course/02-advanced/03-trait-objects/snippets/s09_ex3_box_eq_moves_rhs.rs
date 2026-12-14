// Lesson section 9: Exercises (exercise 3)
// expect-error: E0382
// `a == b` on two Box<dyn Shape> values takes `b` by value, so using `b` afterwards fails.

use std::any::Any;
use std::fmt::Debug;

trait Shape: DynEq + Debug {
    fn area(&self) -> f64;
}
trait DynEq: Any {
    fn dyn_eq(&self, other: &dyn Shape) -> bool;
}
impl<T: Shape + PartialEq> DynEq for T {
    fn dyn_eq(&self, other: &dyn Shape) -> bool {
        let other: &dyn Any = other;
        other.downcast_ref::<T>().is_some_and(|o| self == o)
    }
}
impl PartialEq for dyn Shape {
    fn eq(&self, other: &Self) -> bool {
        self.dyn_eq(other)
    }
}

#[derive(Debug, PartialEq)]
struct Circle { r: f64 }
impl Shape for Circle { fn area(&self) -> f64 { 3.0 * self.r * self.r } }

fn main() {
    let a: Box<dyn Shape> = Box::new(Circle { r: 1.0 });
    let b: Box<dyn Shape> = Box::new(Circle { r: 1.0 });
    assert!(a == b); // compiles, but moves `b`
    println!("{b:?}");
}
