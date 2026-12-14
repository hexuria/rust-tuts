// Lesson section 3: Default for structs and enums

#[derive(Debug, Default)]
struct Config { verbose: bool, retries: u32, name: String }

#[derive(Debug, Default)]
enum Level { #[default] Low, High }

fn main() {
    let cfg = Config { retries: 3, ..Default::default() };
    println!("{cfg:?}");                   // Config { verbose: false, retries: 3, name: "" }
    println!("{:?}", Level::default());    // Low
    let _ = Level::High;
}

// expect-stdout:
// Config { verbose: false, retries: 3, name: "" }
// Low
