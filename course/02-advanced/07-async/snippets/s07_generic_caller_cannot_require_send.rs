// expect-error
// Lesson section 7: Async in traits and closures
// A generic caller cannot spawn the future of a bare `async fn` trait method:
// nothing says it is Send. std-only copy: `spawn` has tokio::spawn's bounds.

use std::future::Future;
use std::sync::Arc;

fn spawn<F>(future: F)
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    drop(future);
}

pub trait Store {
    #[allow(async_fn_in_trait)]
    async fn get(&self, key: u32) -> Option<String>;
}

pub fn spawn_get<S: Store + Send + Sync + 'static>(s: Arc<S>) {
    spawn(async move {
        let _ = s.get(1).await;
    });
}

fn main() {}
