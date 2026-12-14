// Lesson section 2: Generic strategies: static dispatch, defaults, zero-sized types

use std::marker::PhantomData;

trait Rounding {
    // Round a value in ten-thousandths of a cent to whole cents.
    fn round(x: u64) -> u64;
}
struct Up;
struct Down;
impl Rounding for Up { fn round(x: u64) -> u64 { x.div_ceil(10_000) } }
impl Rounding for Down { fn round(x: u64) -> u64 { x / 10_000 } }

struct Tax<R: Rounding> {
    basis_points: u64, // 1 bp = 0.01 %
    _rounding: PhantomData<R>,
}

impl<R: Rounding> Tax<R> {
    fn new(basis_points: u64) -> Self { Tax { basis_points, _rounding: PhantomData } }
    fn on(&self, cents: u64) -> u64 { R::round(cents * self.basis_points) }
}

fn main() {
    let up = Tax::<Up>::new(825);     // 8.25 %
    let down = Tax::<Down>::new(825);
    println!("{} {}", up.on(999), down.on(999)); // 83 82
}

// expect-stdout:
// 83 82
