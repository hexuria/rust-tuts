// Lesson section 2: cfg!() is a plain bool; both branches are compiled

fn log_level() -> &'static str {
    if cfg!(debug_assertions) { "debug" } else { "info" }
}

fn main() {
    println!("level = {}", log_level());

    // Both arms must type-check on every target, because cfg! only picks a value.
    let sep = if cfg!(windows) { '\\' } else { '/' };
    println!("path separator for this target is one char: {}", sep.len_utf8() == 1);

    // cfg! takes the same predicates as #[cfg].
    let fancy = cfg!(all(feature = "color", not(feature = "verbose")));
    println!("fancy = {fancy}");
}

// expect-stdout:
// level = debug
// path separator for this target is one char: true
// fancy = true
