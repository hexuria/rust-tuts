// Lesson section 8: Collecting, folding and performance
// expect-error: E0308

fn main() {
    let k = 2;
    let () = (1..4).map(|x| x * k).filter(|x| *x > 2);
    // error[E0308]: mismatched types
    // The note spells out the full type; with closure locations elided it reads
    // Filter<Map<std::ops::Range<{integer}>, {closure@...}>, {closure@...}>
}
