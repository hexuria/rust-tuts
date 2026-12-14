// Lesson section 1: an item that is configured out does not exist
// expect-error: E0425

#[cfg(feature = "verbose")]
fn trace(msg: &str) {
    eprintln!("[trace] {msg}");
}

fn main() {
    trace("starting");
}
