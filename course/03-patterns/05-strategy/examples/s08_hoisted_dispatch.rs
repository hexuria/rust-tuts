// Lesson section 8: Choosing an encoding

trait Kernel { fn step(&self, x: u64) -> u64; }
struct AddOne;
struct Double;
impl Kernel for AddOne { fn step(&self, x: u64) -> u64 { x + 1 } }
impl Kernel for Double { fn step(&self, x: u64) -> u64 { x.wrapping_mul(2) } }

fn run<K: Kernel>(k: K, n: u32) -> u64 {
    let mut x = 1;
    for _ in 0..n { x = k.step(x); } // statically dispatched, inlinable
    x
}

fn main() {
    let choice = std::env::args().count(); // a runtime value: 1 with no arguments
    let result = match choice {
        1 => run(AddOne, 10),
        _ => run(Double, 10),
    };
    println!("{result}"); // 11
}

// expect-stdout:
// 11
