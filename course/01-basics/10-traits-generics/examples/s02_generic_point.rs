// Lesson section 2: generic structs, enums and their impl blocks

#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// Methods for every Point<T>: `impl<T>` declares T, then `Point<T>` uses it.
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// Methods only for Point<f64>: no type parameter to declare.
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn main() {
    let integer = Point { x: 5, y: 10 };       // Point<i32>
    let float = Point { x: 3.0, y: 4.0 };      // Point<f64>
    let words = Point { x: "left", y: "right" }; // Point<&str>

    println!("{} {} {}", integer.x(), float.x(), words.x()); // 5 3 left
    println!("{}", float.distance_from_origin());           // 5
    println!("{words:?}");                                   // Point { x: "left", y: "right" }
}

// expect-stdout:
// 5 3 left
// 5
// Point { x: "left", y: "right" }
