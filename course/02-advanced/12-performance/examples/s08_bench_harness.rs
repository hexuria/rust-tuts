// Lesson section 8: Measuring honestly
// expect: no-run

use std::hint::black_box;
use std::time::{Duration, Instant};

/// Times `f` and prints the median time per call over several samples.
fn bench<T>(name: &str, iters: u32, mut f: impl FnMut() -> T) -> Duration {
    // Warm up caches, the branch predictor and the CPU clock.
    for _ in 0..iters / 10 {
        black_box(f());
    }
    let mut samples: Vec<Duration> = (0..11)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..iters {
                black_box(f());
            }
            start.elapsed() / iters
        })
        .collect();
    samples.sort();
    let (min, median, max) = (samples[0], samples[5], samples[10]);
    println!("{name:<12} median {median:>10.2?}  (min {min:.2?}, max {max:.2?})");
    median
}

fn dot_index(a: &[u64], b: &[u64]) -> u64 {
    let mut sum = 0u64;
    for i in 0..a.len() {
        sum = sum.wrapping_add(a[i].wrapping_mul(b[i]));
    }
    sum
}

fn dot_zip(a: &[u64], b: &[u64]) -> u64 {
    a.iter().zip(b).fold(0u64, |s, (x, y)| s.wrapping_add(x.wrapping_mul(*y)))
}

fn main() {
    let a: Vec<u64> = (0..10_000).collect();
    let b: Vec<u64> = (0..10_000).rev().collect();
    // black_box the inputs too, or the compiler may specialise for these exact slices.
    bench("dot_index", 2_000, || dot_index(black_box(&a), black_box(&b)));
    bench("dot_zip", 2_000, || dot_zip(black_box(&a), black_box(&b)));
}
