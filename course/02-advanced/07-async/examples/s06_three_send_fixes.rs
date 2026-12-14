// Lesson section 6: Send, 'static and tokio::spawn

use std::rc::Rc;
use std::sync::{Arc, Mutex};

async fn save(_v: u32) {}

#[tokio::main]
async fn main() {
    // Fix 1: end the guard's scope before the await.
    let counter = Arc::new(Mutex::new(0u32));
    let c = Arc::clone(&counter);
    tokio::spawn(async move {
        let v = {
            let mut guard = c.lock().unwrap();
            *guard += 1;
            *guard
        }; // guard dropped here
        save(v).await;
    })
    .await
    .unwrap();

    // Fix 2: an async-aware mutex whose guard is Send.
    let counter2 = Arc::new(tokio::sync::Mutex::new(0u32));
    let c2 = Arc::clone(&counter2);
    tokio::spawn(async move {
        let mut guard = c2.lock().await;
        *guard += 1;
        save(*guard).await; // fine: tokio's MutexGuard<u32> is Send
    })
    .await
    .unwrap();

    // Fix 3: keep !Send state on one thread with a LocalSet.
    let local = tokio::task::LocalSet::new();
    let out = local
        .run_until(async {
            tokio::task::spawn_local(async {
                let shared = Rc::new(5);
                save(1).await;
                *shared
            })
            .await
            .unwrap()
        })
        .await;
    assert_eq!(out, 5);
}
