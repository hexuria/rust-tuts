// Lesson section 2: Generic strategies: static dispatch, defaults, zero-sized types

use std::mem::size_of;

trait Discount {
    fn apply(&self, cents: u64) -> u64;
}

struct NoDiscount;
struct Percent(u64);

impl Discount for NoDiscount {
    fn apply(&self, c: u64) -> u64 { c }
}
impl Discount for Percent {
    fn apply(&self, c: u64) -> u64 { c - c * self.0 / 100 }
}

// Forwarding impl: a boxed strategy is itself a strategy.
impl<D: Discount + ?Sized> Discount for Box<D> {
    fn apply(&self, c: u64) -> u64 { (**self).apply(c) }
}

struct Checkout<D: Discount> {
    items: Vec<u64>,
    discount: D,
}

impl<D: Discount> Checkout<D> {
    fn new(discount: D) -> Self { Checkout { items: Vec::new(), discount } }
    fn add(&mut self, cents: u64) -> &mut Self { self.items.push(cents); self }
    fn total(&self) -> u64 { self.discount.apply(self.items.iter().sum()) }
}

fn main() {
    let mut a = Checkout::new(NoDiscount);
    a.add(1200).add(800);
    let mut b = Checkout::new(Percent(25));
    b.add(1200).add(800);
    // Generic context, runtime-chosen strategy: works thanks to the Box impl.
    let chosen: Box<dyn Discount> = if b.total() > 1000 { Box::new(Percent(10)) } else { Box::new(NoDiscount) };
    let mut c = Checkout::new(chosen);
    c.add(2000);
    println!("{} {} {}", a.total(), b.total(), c.total()); // 2000 1500 1800
    println!("{}", size_of::<NoDiscount>());                // 0
}

// expect-stdout:
// 2000 1500 1800
// 0
