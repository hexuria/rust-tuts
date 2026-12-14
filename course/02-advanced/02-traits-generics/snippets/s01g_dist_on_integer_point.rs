// Lesson section 1: Generics and monomorphization
// expect-error: E0599
// `dist` exists only in `impl Point<f64>`.

struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }
}

impl Point<f64> {
    fn dist(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

fn main() {
    let q = Point::new(1, 2);
    println!("{}", q.dist());
}
