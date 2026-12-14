// Lesson section 2: Overflow: debug vs release, and saying what you mean
// expect: panic

fn main() {
    let x: u8 = std::env::args().count() as u8 + 254; // 255 when run with no arguments
    let y = x + 1;
    println!("{y}");
}
// cargo run            -> thread 'main' panicked at src/main.rs:3:13: attempt to add with overflow
// cargo run --release  -> 0
