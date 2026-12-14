// Primer: Before the exercises
// expect-error: E0277

use std::ops::Add;

#[derive(Debug, Clone, Copy, Default)]
struct Money(u32);

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money {
        Money(self.0 + o.0)
    }
}

fn main() {
    let total: Money = vec![Money(2), Money(5)].into_iter().sum();
    // error[E0277]: a value of type `Money` cannot be made by summing an iterator over elements of type `Money`
    println!("{total:?}");
}
