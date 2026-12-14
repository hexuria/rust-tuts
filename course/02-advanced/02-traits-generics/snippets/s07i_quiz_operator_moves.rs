// Lesson section 7: Operator and conversion traits (quiz)
// expect-error: E0382

use std::ops::Add;

#[derive(Debug, Clone, PartialEq)]
struct Money {
    cents: i64,
}

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money {
        Money { cents: self.cents + o.cents }
    }
}

fn main() {
    let a = Money { cents: 100 };
    let b = Money { cents: 250 };
    let c = a + b;
    println!("{:?} {:?}", c, a);
}
