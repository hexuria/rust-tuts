// expect-error
// Lesson section 6: Send, 'static and tokio::spawn
// Quiz: an explicit drop(guard) before the await is not enough for the Send
// check in rustc 1.97. std-only copy: `spawn` has tokio::spawn's bounds.

use std::future::Future;
use std::sync::{Arc, Mutex};

fn spawn<F>(future: F)
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    drop(future);
}

async fn save(_v: u32) {}

fn main() {
    let counter = Arc::new(Mutex::new(0u32));
    let c = Arc::clone(&counter);
    spawn(async move {
        let mut guard = c.lock().unwrap();
        *guard += 1;
        let v = *guard;
        drop(guard);           // explicit drop before the await
        save(v).await;
    });
}
