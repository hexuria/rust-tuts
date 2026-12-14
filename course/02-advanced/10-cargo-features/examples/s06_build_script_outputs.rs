// Lesson section 6: what build.rs passed to the compiler
// `ansi_colors` comes from cargo::rustc-cfg and TUTS_BUILD_PROFILE from cargo::rustc-env.
// The expected output is for a unix target and a debug build (`cargo run`).

fn main() {
    println!("ansi_colors = {}", cfg!(ansi_colors));
    println!("profile     = {}", env!("TUTS_BUILD_PROFILE"));
}

// expect-stdout:
// ansi_colors = true
// profile     = debug
