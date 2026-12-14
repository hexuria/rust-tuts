// Primer: Before the exercises

fn main() {
    let grams: u64 = 2_500;
    println!("{}", grams / 1000); // 2: integer division truncates
    println!("{}", grams.div_ceil(1000)); // 3: rounds up
    println!("{}", 0_u64.div_ceil(1000)); // 0

    let c: u64 = 15;
    println!("{}", c - c * 10 / 100); // 14: the discount (1.5) rounds down
    println!("{}", c * (100 - 10) / 100); // 13: the price (13.5) rounds down
    println!("{}", 100_u64.saturating_sub(250)); // 0 instead of an overflow panic
    println!("{:?}", 100_u64.checked_sub(250)); // None
    println!("{}", u64::from(7_u32) * 2); // 14: lossless widening, no `as`
}

// expect-stdout:
// 2
// 3
// 0
// 14
// 13
// 0
// None
// 14
