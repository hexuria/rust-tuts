// expect-error: E0373
// Lesson section 2: async fn as a state machine

use std::future::Future;

fn make() -> impl Future<Output = usize> {
    let name = String::from("ferris");
    async { name.len() }
}
