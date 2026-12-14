// Overview section 11: no_std, core and alloc

#![no_std]
extern crate alloc;
extern crate std; // only for println! in this demo

use alloc::collections::BTreeMap;
use core::fmt::Write;
use std::println;

struct Buf { bytes: [u8; 32], len: usize }

impl Write for Buf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        let dest = self.bytes.get_mut(self.len..end).ok_or(core::fmt::Error)?;
        dest.copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

fn main() {
    // core only: format into a stack buffer, no heap.
    let mut buf = Buf { bytes: [0; 32], len: 0 };
    let celsius = 21;
    write!(buf, "temp={celsius}C").unwrap();
    println!("{}", core::str::from_utf8(&buf.bytes[..buf.len]).unwrap()); // temp=21C

    // alloc: collections, but no HashMap (its random seed needs std).
    let mut counts = BTreeMap::new();
    for w in ["led", "fan", "led"] {
        *counts.entry(w).or_insert(0) += 1;
    }
    println!("{counts:?}"); // {"fan": 1, "led": 2}
}

// expect-stdout:
// temp=21C
// {"fan": 1, "led": 2}
