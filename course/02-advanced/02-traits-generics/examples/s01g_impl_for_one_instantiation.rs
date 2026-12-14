// Lesson section 1: Generics and monomorphization

struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }
    fn x(&self) -> &T {
        &self.x
    }
}

impl Point<f64> {
    fn dist(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

fn main() {
    let p = Point::new(3.0, 4.0);
    println!("{} {}", p.x(), p.dist()); // 3 5
    let q = Point::new(1, 2);
    println!("{}", q.x()); // 1
}

// expect-stdout:
// 3 5
// 1
