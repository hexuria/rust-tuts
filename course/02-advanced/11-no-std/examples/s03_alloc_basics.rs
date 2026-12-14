// Lesson section 3: extern crate alloc
// A #![no_std] crate: Vec, String, Box, BTreeMap, vec! and format! all come
// from alloc and must be imported. std is linked only for println!.
#![no_std]
extern crate alloc;
extern crate std;
use std::println;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec; // the vec! macro (and the vec module)
use alloc::vec::Vec;

fn main() {
    let mut stock: BTreeMap<String, u32> = BTreeMap::new();
    for (item, qty) in [("bolt", 40), ("nut", 25), ("bolt", 10), ("gear", 3)] {
        *stock.entry(item.to_string()).or_insert(0) += qty;
    }
    println!("{stock:?}"); // BTreeMap iterates in key order

    let low: Vec<&str> = stock
        .iter()
        .filter(|&(_, &qty)| qty < 30)
        .map(|(name, _)| name.as_str())
        .collect();
    println!("low: {low:?}");

    let label: String = format!("{} kinds", stock.len());
    let rule: Box<dyn Fn(u32) -> bool> = Box::new(|qty| qty >= 10);
    let sizes = vec![8u8, 10, 12];
    println!("{label}, rule(5)={}, sizes={sizes:?}", rule(5));
}

// expect-stdout:
// {"bolt": 50, "gear": 3, "nut": 25}
// low: ["gear", "nut"]
// 3 kinds, rule(5)=false, sizes=[8, 10, 12]
