// Lesson section 5: The alternative: config structs with `Default`

#[non_exhaustive]
#[derive(Debug, Default)]
pub struct Config {
    pub port: u16,
    pub verbose: bool,
}

// What a downstream crate has to write instead of a struct literal:
fn main() {
    let mut cfg = Config::default();
    cfg.port = 80;
    cfg.verbose = true;
    println!("{cfg:?}");
}

// expect-stdout:
// Config { port: 80, verbose: true }
