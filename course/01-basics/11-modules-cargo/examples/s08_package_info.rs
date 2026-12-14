// Lesson section 8: Cargo.toml, versions and Cargo.lock (Cargo passes package facts to the compiler)

fn main() {
    // env! reads variables that Cargo sets while compiling, from Cargo.toml.
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    println!("{}", env!("CARGO_PKG_DESCRIPTION"));
    // true in the dev profile, false with --release (unless the profile says otherwise)
    println!("debug assertions: {}", cfg!(debug_assertions));
}

// expect-stdout:
// basics-11-modules-cargo 0.1.0
// Modules, crates and Cargo
// debug assertions: true
