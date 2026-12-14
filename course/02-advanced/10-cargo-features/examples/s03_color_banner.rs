// Lesson section 3: an example with required-features
// Cargo.toml: [[example]] name = "s03_color_banner", required-features = ["color"].
// `color` is a default feature, so a plain `cargo run --example` builds it.
// The expected output is for a unix target, where build.rs sets `ansi_colors`.

fn paint(text: &str) -> String {
    if cfg!(ansi_colors) {
        format!("\x1b[32m{text}\x1b[0m")    // green on terminals that speak ANSI
    } else {
        text.to_string()
    }
}

fn main() {
    let s = paint("ok");
    println!("{s:?}");    // Debug makes the escape codes visible
}

// expect-stdout:
// "\u{1b}[32mok\u{1b}[0m"
