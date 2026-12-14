// Overview section 7: Async Rust (quiz)
// expect-warning: unused implementer of `Future` that must be used
// The same mistake without tokio, so plain rustc can check the warning text:
// calling an async fn builds a future and drops it unpolled.

async fn hello() { println!("hello"); }

fn main() {
    hello();
    println!("after");
}
