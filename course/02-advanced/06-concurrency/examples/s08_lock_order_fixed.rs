// Lesson section 8: Deadlock from lock ordering (fixed with a global lock order)

use std::sync::Mutex;
use std::thread;

struct Account {
    id: u32,
    balance: Mutex<i64>,
}

fn transfer(from: &Account, to: &Account, amount: i64) {
    // Always lock the lower id first, whatever the direction.
    let (first, second) = if from.id < to.id { (from, to) } else { (to, from) };
    let mut g1 = first.balance.lock().unwrap();
    let mut g2 = second.balance.lock().unwrap();
    let (from_bal, to_bal) = if from.id < to.id { (&mut *g1, &mut *g2) } else { (&mut *g2, &mut *g1) };
    *from_bal -= amount;
    *to_bal += amount;
}

fn main() {
    let x = Account { id: 1, balance: Mutex::new(100) };
    let y = Account { id: 2, balance: Mutex::new(100) };
    thread::scope(|s| {
        s.spawn(|| for _ in 0..100_000 { transfer(&x, &y, 1) });
        s.spawn(|| for _ in 0..100_000 { transfer(&y, &x, 1) });
    });
    let (bx, by) = (*x.balance.lock().unwrap(), *y.balance.lock().unwrap());
    println!("{bx} {by}");
    assert_eq!((bx, by), (100, 100));
}

// expect-stdout:
// 100 100
