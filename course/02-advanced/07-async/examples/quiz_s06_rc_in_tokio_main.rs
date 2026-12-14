// Lesson section 6: Send, 'static and tokio::spawn
// Quiz: the body of #[tokio::main] is not spawned, so it need not be Send.

use std::rc::Rc;
use std::time::Duration;

#[tokio::main]
async fn main() {
    let shared = Rc::new(5);
    tokio::time::sleep(Duration::from_millis(10)).await; // Rc alive across await
    let (a, b) = tokio::join!(async { *shared + 1 }, async { *shared + 2 });
    println!("{a} {b}");
}

// expect-stdout:
// 6 7
