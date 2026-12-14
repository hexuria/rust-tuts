// Lesson section 2 quiz: unsuffixed float literals default to f64

struct Point<T> {
    x: T,
    y: T,
}

impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn main() {
    let p = Point { x: 6.0, y: 8.0 };
    println!("{}", p.distance_from_origin());   // 10
}

// expect-stdout:
// 10
