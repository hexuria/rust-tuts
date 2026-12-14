// Primer: Before the exercises
// expect-stdout:
// 10
// Money(7)
// Money(7)

use std::iter::Sum;
use std::ops::Add;

#[derive(Debug, Clone, Copy, Default)]
struct Money(u32);

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money {
        Money(self.0 + o.0)
    }
}

// Iterator::sum needs this separate trait; Add alone is not enough.
impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::default(), |acc, m| acc + m)
    }
}

fn main() {
    // fold: start value, then combine each item into the accumulator.
    let n = (1..=4).fold(0, |acc, x| acc + x);
    println!("{n}"); // 10

    let wallet = vec![Money(2), Money(5)];
    let by_fold = wallet.iter().copied().fold(Money::default(), |acc, m| acc + m);
    let by_sum: Money = wallet.into_iter().sum();
    println!("{by_fold:?}"); // Money(7)
    println!("{by_sum:?}"); // Money(7)
}
