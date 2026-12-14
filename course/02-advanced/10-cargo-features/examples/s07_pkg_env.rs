// Lesson section 7: env!, option_env! and the variables Cargo sets for rustc

fn main() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    println!("{}", env!("CARGO_PKG_DESCRIPTION"));
    println!("crate name: {}", env!("CARGO_CRATE_NAME"));   // the example's crate
    let dir = env!("CARGO_MANIFEST_DIR");                     // absolute path
    println!("manifest dir ends with: {}", dir.ends_with("10-cargo-features"));

    // option_env! gives Option<&'static str>: None when unset at compile time.
    let maybe: Option<&'static str> = option_env!("TUTS_NOT_SET_ANYWHERE");
    println!("{maybe:?}");

    // Both are compile time. std::env::var reads the environment at run time.
    println!("{}", std::env::var("TUTS_NOT_SET_ANYWHERE").is_err());
}

// expect-stdout:
// advanced-10-cargo-features 0.1.0
// Cargo features, cfg and build scripts
// crate name: s07_pkg_env
// manifest dir ends with: true
// None
// true
