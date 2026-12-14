// Overview lesson 1: Newtype

use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Meters(f64);
#[derive(Debug, Clone, Copy)]
struct Feet(f64);

impl From<Feet> for Meters {
    fn from(f: Feet) -> Self { Meters(f.0 * 0.3048) }
}

impl Add for Meters {
    type Output = Meters;
    fn add(self, rhs: Meters) -> Meters { Meters(self.0 + rhs.0) }
}

fn main() {
    let runway = Meters(100.0);
    let taxiway: Meters = Feet(1000.0).into();
    println!("{:?}", runway + taxiway); // Meters(404.8)
}

// expect-stdout:
// Meters(404.8)
