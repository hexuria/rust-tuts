// Lesson section 2: cfg!() does not remove code, so the dead branch must still compile
// expect-error: E0425

#[cfg(feature = "verbose")]
fn trace(msg: &str) {
    eprintln!("[trace] {msg}");
}

fn main() {
    if cfg!(feature = "verbose") {
        trace("starting");
    }
}
