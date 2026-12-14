// Lesson section 6: Bounds checks, iterators, inline and cold

// Indexing b[i]: the compiler cannot prove i < b.len(), so it checks
// every iteration (and panics if b is shorter).
fn dot_index(a: &[u64], b: &[u64]) -> u64 {
    let mut sum = 0;
    for i in 0..a.len() {
        sum += a[i] * b[i];
    }
    sum
}

// Reslice once: a single check up front, none inside the loop.
fn dot_reslice(a: &[u64], b: &[u64]) -> u64 {
    let b = &b[..a.len()];
    let mut sum = 0;
    for i in 0..a.len() {
        sum += a[i] * b[i];
    }
    sum
}

// zip stops at the shorter slice: no index, no check, no panic path.
fn dot_zip(a: &[u64], b: &[u64]) -> u64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn main() {
    let a: Vec<u64> = (1..=1000).collect();
    let b: Vec<u64> = (1..=1000).rev().collect();
    println!("{}", dot_index(&a, &b));
    println!("{}", dot_reslice(&a, &b));
    println!("{}", dot_zip(&a, &b));
}

// expect-stdout:
// 167167000
// 167167000
// 167167000
