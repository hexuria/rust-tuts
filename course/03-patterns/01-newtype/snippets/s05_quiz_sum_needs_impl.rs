// Lesson section 5: Boilerplate and delegation
// expect-error: E0277

use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Meters(f64);

impl Add for Meters {
    type Output = Meters;
    fn add(self, o: Meters) -> Meters { Meters(self.0 + o.0) }
}

fn main() {
    let legs = [Meters(1.5), Meters(2.5)];
    let total: Meters = legs.iter().copied().sum();
    println!("{total:?}");
}
