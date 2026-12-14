// Lesson section 5: Boilerplate and delegation

use std::iter::Sum;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct SquareMeters(f64);

impl Add for Meters {
    type Output = Meters;
    fn add(self, o: Meters) -> Meters { Meters(self.0 + o.0) }
}
impl Sub for Meters {
    type Output = Meters;
    fn sub(self, o: Meters) -> Meters { Meters(self.0 - o.0) }
}
impl Mul<f64> for Meters {
    type Output = Meters;
    fn mul(self, k: f64) -> Meters { Meters(self.0 * k) }
}
impl Mul<Meters> for f64 {
    type Output = Meters;
    fn mul(self, m: Meters) -> Meters { Meters(self * m.0) }
}
impl Sum for Meters {
    fn sum<I: Iterator<Item = Meters>>(iter: I) -> Meters {
        iter.fold(Meters::default(), Add::add)
    }
}

// Deliberately no Mul<Meters> for Meters: the product is an area.
fn area(w: Meters, h: Meters) -> SquareMeters {
    SquareMeters(w.0 * h.0)
}

fn main() {
    let legs = [Meters(1.5), Meters(2.25), Meters(0.25)];
    let total: Meters = legs.iter().copied().sum();
    println!("{total:?}"); // Meters(4.0)
    println!("{:?}", 2.0 * total - Meters(1.0)); // Meters(7.0)
    println!("{:?}", area(Meters(3.0), Meters(4.0))); // SquareMeters(12.0)
}

// expect-stdout:
// Meters(4.0)
// Meters(7.0)
// SquareMeters(12.0)
