// Lesson section 6: Bounds checks, iterators, inline and cold
// expect: panic

fn dot_index(a: &[u64], b: &[u64]) -> u64 {
    let mut sum = 0;
    for i in 0..a.len() {
        sum += a[i] * b[i];
    }
    sum
}

fn main() {
    println!("{}", dot_index(&[1, 2, 3], &[1, 2]));
}
