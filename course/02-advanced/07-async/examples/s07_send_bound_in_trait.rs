// Lesson section 7: Async in traits and closures

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

pub trait Store {
    // Desugared form: the trait promises a Send future.
    fn get(&self, key: u32) -> impl Future<Output = u32> + Send;
}

struct Mem;

impl Store for Mem {
    // Implementors can still write `async fn`; it must satisfy the Send bound.
    async fn get(&self, key: u32) -> u32 {
        key * 10
    }
}

fn spawn_get<S: Store + Send + Sync + 'static>(s: Arc<S>) -> tokio::task::JoinHandle<u32> {
    tokio::spawn(async move { s.get(1).await })
}

// For dyn: box the future by hand.
pub trait DynStore: Send + Sync {
    fn get(&self, key: u32) -> Pin<Box<dyn Future<Output = u32> + Send + '_>>;
}

impl DynStore for Mem {
    fn get(&self, key: u32) -> Pin<Box<dyn Future<Output = u32> + Send + '_>> {
        Box::pin(async move { key * 100 })
    }
}

// Not in the lesson text: use both traits.
#[tokio::main]
async fn main() {
    let a = spawn_get(Arc::new(Mem)).await.unwrap();
    let stores: Vec<Box<dyn DynStore>> = vec![Box::new(Mem)];
    let b = stores[0].get(2).await;
    println!("{a} {b}");
}

// expect-stdout:
// 10 200
