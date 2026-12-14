// Lesson section 1: The GoF shape, then five Rust encodings

// Strategy interface
trait Discount {
    fn apply(&self, cents: u64) -> u64;
}

// Concrete strategies
struct NoDiscount;
struct Percent(u64);
struct Flat(u64);

impl Discount for NoDiscount {
    fn apply(&self, cents: u64) -> u64 { cents }
}
impl Discount for Percent {
    fn apply(&self, cents: u64) -> u64 { cents - cents * self.0 / 100 }
}
impl Discount for Flat {
    fn apply(&self, cents: u64) -> u64 { cents.saturating_sub(self.0) }
}

// Context: holds one strategy, delegates to it
struct Checkout {
    discount: Box<dyn Discount>,
}

impl Checkout {
    fn total(&self, items: &[u64]) -> u64 {
        self.discount.apply(items.iter().sum())
    }
}

fn main() {
    let items = [1200, 800];
    let mut c = Checkout { discount: Box::new(NoDiscount) };
    println!("{}", c.total(&items)); // 2000
    c.discount = Box::new(Percent(15));
    println!("{}", c.total(&items)); // 1700
    c.discount = Box::new(Flat(2500));
    println!("{}", c.total(&items)); // 0
}

// expect-stdout:
// 2000
// 1700
// 0
