// Overview section 10: Cargo features, cfg and build scripts
// The first line is "unix" on Linux and macOS (CI runs on x86_64 Linux).

#[cfg(unix)]
fn family() -> &'static str { "unix" }

#[cfg(windows)]
fn family() -> &'static str { "windows" }

#[cfg(not(any(unix, windows)))]
fn family() -> &'static str { "other" }

fn main() {
    println!("{}", family());                    // unix
    let build = if cfg!(debug_assertions) { "debug" } else { "release" };
    println!("{build}");                          // debug (plain cargo run)
    println!("{}", env!("CARGO_PKG_NAME"));       // advanced-00-overview
}

// expect-stdout:
// unix
// debug
// advanced-00-overview
