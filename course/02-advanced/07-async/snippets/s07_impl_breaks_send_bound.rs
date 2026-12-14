// expect-error
// Lesson section 7: Async in traits and closures
// Once the trait promises `+ Send`, an implementation that holds an Rc
// across an .await no longer compiles.

use std::future::Future;
use std::rc::Rc;

pub trait Store {
    fn get(&self, key: u32) -> impl Future<Output = u32> + Send;
}

async fn tick() {}

struct Cached;

impl Store for Cached {
    async fn get(&self, key: u32) -> u32 {
        let local = Rc::new(key);
        tick().await; // Rc alive across this await
        *local
    }
}

fn main() {}
