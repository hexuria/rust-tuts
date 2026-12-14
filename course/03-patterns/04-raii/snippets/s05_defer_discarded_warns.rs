// Lesson section 5: Writing your own guards
// expect-warning: unused `Defer` that must be used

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

