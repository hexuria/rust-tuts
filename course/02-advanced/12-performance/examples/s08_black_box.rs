// Lesson section 8: Measuring honestly

use std::hint::black_box;

fn sum_of_squares(n: u64) -> u64 {
    (1..=n).map(|x| x * x).sum()
}

fn main() {
    // Without black_box, an optimized build may compute this at compile time
    // and a timing loop around it would measure nothing.
    // black_box(input): the optimizer must treat the input as unknown.
    // black_box(output): it must assume the result is used.
    let result = black_box(sum_of_squares(black_box(1000)));
    println!("{result}");
}

// expect-stdout:
// 333833500
