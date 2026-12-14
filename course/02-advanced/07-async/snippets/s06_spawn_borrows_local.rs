// expect-error: E0373
// Lesson section 6: Send, 'static and tokio::spawn
// A spawned task cannot borrow the spawning function's locals.
// std-only copy: `spawn` has tokio::spawn's bounds.

use std::future::Future;

fn spawn<F>(future: F)
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    drop(future);
}

fn main() {
    let names = vec![String::from("a"), String::from("b")];
    spawn(async {
        println!("{}", names.len());
    });
}
