// Overview lesson 10: Extension and sealed traits

trait StrExt { fn word_count(&self) -> usize; }

impl StrExt for str {
    fn word_count(&self) -> usize { self.split_whitespace().count() }
}

mod shape {
    mod private { pub trait Sealed {} }

    pub trait Shape: private::Sealed { fn area(&self) -> f64; }

    pub struct Square(pub f64);
    impl private::Sealed for Square {}
    impl Shape for Square {
        fn area(&self) -> f64 { self.0 * self.0 }
    }
}

use shape::Shape;

fn main() {
    println!("{}", "design patterns in rust".word_count()); // 4
    println!("{}", shape::Square(3.0).area()); // 9
}

// expect-stdout:
// 4
// 9
