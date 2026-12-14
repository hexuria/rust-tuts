// Lesson section 9: `gen` is a reserved keyword in edition 2024 (fine in 2021)
// expect-error

fn gen(seed: u32) -> u32 {
    seed * 31 % 100
}

fn main() {
    println!("{}", 7);
}
