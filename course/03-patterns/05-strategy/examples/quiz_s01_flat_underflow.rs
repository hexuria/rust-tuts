// Lesson section 1: The GoF shape, then five Rust encodings
// expect: panic

trait Discount { fn apply(&self, cents: u64) -> u64; }
struct Percent(u64);
struct Flat(u64);
impl Discount for Percent {
    fn apply(&self, cents: u64) -> u64 { cents - cents * self.0 / 100 }
}
impl Discount for Flat {
    fn apply(&self, cents: u64) -> u64 { cents - self.0 }
}
struct Checkout { discount: Box<dyn Discount> }
impl Checkout {
    fn total(&self, items: &[u64]) -> u64 { self.discount.apply(items.iter().sum()) }
}
fn main() {
    let items = [1200, 800];
    let mut c = Checkout { discount: Box::new(Percent(15)) };
    println!("{}", c.total(&items));
    c.discount = Box::new(Flat(2500));
    println!("{}", c.total(&items));
}
