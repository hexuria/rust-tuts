// Lesson section 8: overflow-checks is on in the dev profile, so this panics
// expect: panic
// With `cargo run --release` (overflow-checks = false) it prints 0 instead.

use std::hint::black_box;

fn main() {
    let x: u8 = black_box(255);   // black_box hides the value from the optimizer
    let y = x + 1;                // dev: panic; release: wraps to 0
    println!("{y}");
}
