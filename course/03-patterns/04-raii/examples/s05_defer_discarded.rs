// Lesson section 5: Writing your own guards
// The unused_must_use warning itself is checked by snippets/s05_defer_discarded_warns.rs.
#![allow(unused_must_use)]

#[must_use = "the closure runs when this guard is dropped; bind it with let _name = ..."]
struct Defer<F: FnOnce()>(Option<F>);
impl<F: FnOnce()> Drop for Defer<F> {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f();
        }
    }
}
fn defer<F: FnOnce()>(f: F) -> Defer<F> {
    Defer(Some(f))
}

fn main() {
    defer(|| println!("a")); // warning, and runs right here
    println!("end");
}

// expect-stdout:
// a
// end
