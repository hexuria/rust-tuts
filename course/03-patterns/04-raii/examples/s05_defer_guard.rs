// Lesson section 5: Writing your own guards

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

fn work(fail: bool) -> Result<(), String> {
    println!("start");
    let _end = defer(|| println!("cleanup 1"));
    let _end2 = defer(|| println!("cleanup 2"));
    if fail {
        return Err("failed".into());
    }
    println!("finished");
    Ok(())
}

fn main() {
    println!("{:?}", work(false));
    println!("{:?}", work(true));
}

// expect-stdout:
// start
// finished
// cleanup 2
// cleanup 1
// Ok(())
// start
// cleanup 2
// cleanup 1
// Err("failed")
