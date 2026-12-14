// Overview section 10: Cargo features, cfg and build scripts (quiz)
// expect-error: E0425

#[cfg(feature = "fast")]
fn turbo() -> u32 { 2 }

fn main() {
    let n = if cfg!(feature = "fast") { turbo() } else { 1 };
    println!("{n}");
}
