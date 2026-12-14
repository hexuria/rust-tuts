// expect-error
// Lesson section 6: Send, 'static and tokio::spawn
// Snippets are compiled by plain rustc without dependencies, so this copy
// replaces tokio::spawn and #[tokio::main] with a local `spawn` that has
// exactly tokio::spawn's bounds. The error is the same one tokio gives:
// "future cannot be sent between threads safely" (no error code).

use std::future::Future;
use std::rc::Rc;

fn spawn<F>(future: F)
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    drop(future);
}

async fn tick() {}

fn main() {
    spawn(async {
        let shared = Rc::new(5);
        tick().await;          // Rc is alive across this await
        println!("{shared}");
    });
}
