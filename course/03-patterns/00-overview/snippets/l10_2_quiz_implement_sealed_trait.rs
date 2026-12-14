// Overview lesson 10: Extension and sealed traits (quiz)
// expect-error: E0277

mod shape {
    mod private { pub trait Sealed {} }
    pub trait Shape: private::Sealed { fn area(&self) -> f64; }
}

struct Circle(f64);

impl shape::Shape for Circle { fn area(&self) -> f64 { 3.14 * self.0 * self.0 } }

fn main() {
    println!("{}", shape::Shape::area(&Circle(1.0)));
}
