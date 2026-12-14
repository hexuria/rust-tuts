// Lesson section 1: #[cfg] removes items, fields, statements and match arms
// Run with the default features (`color` on, `verbose` off) in a debug build.

struct Config {
    name: &'static str,
    #[cfg(feature = "verbose")]
    trace_level: u8,          // the field only exists with `verbose`
}

#[cfg(feature = "color")]
fn greet(c: &Config) -> String {
    format!("\u{2728} {}", c.name)   // sparkles when `color` is on
}

#[cfg(not(feature = "color"))]
fn greet(c: &Config) -> String {
    c.name.to_string()
}

fn main() {
    let c = Config {
        name: "demo",
        #[cfg(feature = "verbose")]
        trace_level: 3,
    };
    println!("{}", greet(&c));

    #[cfg(debug_assertions)]
    println!("debug build");          // this statement is removed in release

    let mode = match 2 {
        #[cfg(feature = "verbose")]
        2 => "verbose two",
        #[cfg(not(feature = "verbose"))]
        2 => "plain two",
        _ => "other",
    };
    println!("{mode}");

    #[cfg(feature = "verbose")]
    println!("trace level {}", c.trace_level);
}

// expect-stdout:
// ✨ demo
// debug build
// plain two
