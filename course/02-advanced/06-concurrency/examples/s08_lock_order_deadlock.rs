// Lesson section 8: Deadlock from lock ordering (usually hangs, so it is only built)
// expect: no-run

use std::sync::Mutex;
use std::thread;

struct Account {
    balance: Mutex<i64>,
}

fn transfer(from: &Account, to: &Account, amount: i64) {
    let mut a = from.balance.lock().unwrap();
    let mut b = to.balance.lock().unwrap(); // waits while still holding `a`
    *a -= amount;
    *b += amount;
}

fn main() {
    let x = Account { balance: Mutex::new(100) };
    let y = Account { balance: Mutex::new(100) };
    thread::scope(|s| {
        s.spawn(|| for _ in 0..100_000 { transfer(&x, &y, 1) });
        s.spawn(|| for _ in 0..100_000 { transfer(&y, &x, 1) });
    });
    println!("finished without deadlock this time");
}
