// Lesson section 7 quiz: CARGO_PKG_NAME keeps hyphens, CARGO_CRATE_NAME does not
// In src/lib.rs: pub const CRATE_NAME: &str = env!("CARGO_CRATE_NAME");

fn main() {
    println!("{}", env!("CARGO_PKG_NAME"));
    println!("{}", advanced_10_cargo_features::CRATE_NAME);
}

// expect-stdout:
// advanced-10-cargo-features
// advanced_10_cargo_features
