// Primer: Before the exercises
// expect: panic
fn main() {
    // black_box hides the value, so the compiler cannot reject the overflow up front
    let x = std::hint::black_box(u8::MAX);
    let y = x + 1; // debug build: panics with "attempt to add with overflow"
    println!("{y}");
}
