// expect-error
// Lesson section 6: Send, 'static and tokio::spawn
// std-only copy: `spawn` has tokio::spawn's bounds (see s06_rc_across_await.rs).
// Fails with "future cannot be sent between threads safely", naming
// std::sync::MutexGuard<'_, u32>.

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
        save(*guard).await;    // guard still alive here
    });
}
