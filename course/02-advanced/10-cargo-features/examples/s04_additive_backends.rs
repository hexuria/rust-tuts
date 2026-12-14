// Lesson section 4: the additive alternative, every enabled backend is available

#[derive(Debug, Clone, Copy, PartialEq)]
enum Backend {
    Plain,
    #[cfg(feature = "tls-rustls")]
    Rustls,
    #[cfg(feature = "tls-native")]
    Native,
}

fn available() -> Vec<Backend> {
    Vec::from([
        Backend::Plain,                 // always there
        #[cfg(feature = "tls-rustls")]
        Backend::Rustls,                // cfg works on array elements too
        #[cfg(feature = "tls-native")]
        Backend::Native,
    ])
}

fn main() {
    // The caller picks at run time; enabling both features is fine.
    let all = available();
    println!("{all:?}");
    println!("preferred: {:?}", all.last().unwrap());
}

// expect-stdout:
// [Plain]
// preferred: Plain
