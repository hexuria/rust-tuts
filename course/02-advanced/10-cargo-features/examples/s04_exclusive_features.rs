// Lesson section 4: the mutually exclusive features anti-pattern
// `tls-rustls` and `tls-native` are features of this package. Enabling both fails:
//   cargo run -p advanced-10-cargo-features --example s04_exclusive_features --features tls-rustls,tls-native

#[cfg(all(feature = "tls-rustls", feature = "tls-native"))]
compile_error!("features `tls-rustls` and `tls-native` are mutually exclusive");

fn backend() -> &'static str {
    if cfg!(feature = "tls-rustls") {
        "rustls"
    } else if cfg!(feature = "tls-native") {
        "native-tls"
    } else {
        "none"
    }
}

fn main() {
    println!("tls backend: {}", backend());
}

// expect-stdout:
// tls backend: none
