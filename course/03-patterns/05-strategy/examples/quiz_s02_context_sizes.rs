// Lesson section 2: Generic strategies: static dispatch, defaults, zero-sized types

#![allow(dead_code)]
use std::mem::size_of;
trait Discount { fn apply(&self, c: u64) -> u64; }
struct NoDiscount;
struct Percent(u64);
impl Discount for NoDiscount { fn apply(&self, c: u64) -> u64 { c } }
impl Discount for Percent { fn apply(&self, c: u64) -> u64 { c - c * self.0 / 100 } }
impl<D: Discount + ?Sized> Discount for Box<D> {
    fn apply(&self, c: u64) -> u64 { (**self).apply(c) }
}
struct Checkout<D: Discount> { items: Vec<u64>, discount: D }
fn main() {
    println!("{} {} {}",
        size_of::<Checkout<NoDiscount>>(),
        size_of::<Checkout<Percent>>(),
        size_of::<Checkout<Box<dyn Discount>>>());
}

// expect-stdout:
// 24 32 40
