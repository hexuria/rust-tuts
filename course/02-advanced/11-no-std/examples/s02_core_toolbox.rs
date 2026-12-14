// Lesson section 2: what you keep without std
// A #![no_std] crate that links std back in only for println!, so every other
// name below must come from core (the prelude is core's, not std's).
#![no_std]
extern crate std;
use std::println;

use core::cell::Cell;
use core::net::Ipv4Addr;
use core::sync::atomic::{AtomicU32, Ordering};
use core::time::Duration;

fn main() {
    let mut readings = [21, 19, 25, 23];
    readings.sort_unstable(); // sort_unstable is in core; sort (stable) needs alloc
    let max = readings.iter().copied().max();
    println!("{readings:?} max={max:?}");

    let ip: Ipv4Addr = "192.168.1.20".parse().unwrap();
    println!("{ip} private={}", ip.is_private());

    let timeout = Duration::from_millis(1500) * 2;
    println!("{timeout:?}");

    let hits = Cell::new(0u8);
    hits.set(hits.get() + 1);
    let total = AtomicU32::new(10);
    total.fetch_add(5, Ordering::Relaxed);
    println!("cell={} atomic={}", hits.get(), total.load(Ordering::Relaxed));

    let x: f64 = -2.5;
    println!("abs={} clamp={}", x.abs(), x.clamp(-1.0, 1.0));
}

// expect-stdout:
// [19, 21, 23, 25] max=Some(25)
// 192.168.1.20 private=true
// 3s
// cell=1 atomic=15
// abs=2.5 clamp=-1
