// Primer: Before the exercises
// expect-stdout:
// true
// false
// true
// true

fn main() {
    // Strings compare character by character, so "1.10.0" sorts before "1.9.0".
    println!("{}", "1.10.0" < "1.9.0"); // true
    // Tuples compare field by field, left to right: version order.
    println!("{}", (1, 10, 0) < (1, 9, 0)); // false
    // A requirement is a half-open range low <= v < high.
    let (low, high) = ((1, 2, 3), (2, 0, 0));
    let v = (1, 10, 0);
    println!("{}", low <= v && v < high); // true
    println!("{}", u64::MAX.saturating_add(1) == u64::MAX); // true
}
