// Primer: Before the exercises
// expect-error: E0308
fn main() {
    let limit = 10u64;
    // take_while hands the closure a &u64, and &u64 < u64 does not type-check
    let v: Vec<u64> = (0..20u64).take_while(|n| n < limit).collect();
    println!("{v:?}");
}
