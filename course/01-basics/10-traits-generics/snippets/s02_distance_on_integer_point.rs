// Lesson section 2: a method in `impl Point<f64>` does not exist on Point<i32>
// expect-error: E0599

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
    let p = Point { x: 3, y: 4 };
    println!("{}", p.distance_from_origin());   // error[E0599]: no method named `distance_from_origin` found
}
