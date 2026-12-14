// Lesson section 4: Dyn compatibility

trait Shape: ShapeClone {
    fn area(&self) -> f64;
}

// Helper supertrait with a blanket impl: every Clone shape gets clone_box for free.
trait ShapeClone {
    fn clone_box(&self) -> Box<dyn Shape>;
}
impl<T: Shape + Clone + 'static> ShapeClone for T {
    fn clone_box(&self) -> Box<dyn Shape> {
        Box::new(self.clone())
    }
}
impl Clone for Box<dyn Shape> {
    fn clone(&self) -> Self {
        // (**self) names the dyn Shape explicitly, so the call goes through the vtable
        (**self).clone_box()
    }
}

#[derive(Clone)]
struct Circle { r: f64 }
impl Shape for Circle { fn area(&self) -> f64 { 3.0 * self.r * self.r } }

fn main() {
    let a: Box<dyn Shape> = Box::new(Circle { r: 2.0 });
    let b = a.clone();
    assert_eq!(b.area(), 12.0);
    let v: Vec<Box<dyn Shape>> = vec![a, b];
    let w = v.clone();
    assert_eq!(w.len(), 2);
    println!("ok");
}

// expect-stdout:
// ok
