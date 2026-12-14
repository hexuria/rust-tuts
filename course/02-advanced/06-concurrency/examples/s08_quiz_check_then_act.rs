// Lesson section 8: Check-then-act (quiz; the racy balance varies per run)

use std::sync::Mutex;
use std::thread;

fn withdraw_racy(balance: &Mutex<i64>, amount: i64) -> bool {
    let enough = *balance.lock().unwrap() >= amount; // lock, read, unlock
    if enough {
        thread::yield_now(); // widen the window so the race shows up
        *balance.lock().unwrap() -= amount; // lock again: the check may be stale
        true
    } else {
        false
    }
}

fn withdraw(balance: &Mutex<i64>, amount: i64) -> bool {
    let mut b = balance.lock().unwrap(); // one guard covers check and act
    if *b >= amount {
        *b -= amount;
        true
    } else {
        false
    }
}

fn run(f: fn(&Mutex<i64>, i64) -> bool) -> i64 {
    let balance = Mutex::new(100);
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| f(&balance, 100));
        }
    });
    balance.into_inner().unwrap()
}

fn main() {
    let mut worst = 0;
    for _ in 0..200 {
        worst = worst.min(run(withdraw_racy));
    }
    println!("racy: lowest final balance seen = {worst}");

    for _ in 0..200 {
        assert_eq!(run(withdraw), 0);
    }
    println!("fixed: always 0");
}
