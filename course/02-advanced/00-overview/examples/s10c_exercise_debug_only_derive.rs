// Overview section 10: Cargo features, cfg and build scripts (exercise solution)

#[cfg_attr(debug_assertions, derive(Debug))]
struct Config { retries: u32 }

fn main() {
    let c = Config { retries: 3 };
    println!("retries = {}", c.retries);
    #[cfg(debug_assertions)]
    println!("{c:?}");
}

// expect-stdout:
// retries = 3
// Config { retries: 3 }
