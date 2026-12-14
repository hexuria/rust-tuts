// Primer: #[tokio::test] is a fresh current-thread runtime
// expect-stdout:
// spawned task ran on: main
// sum = 6

use tokio::runtime::Builder;

// Roughly what #[tokio::test] turns an `async fn` test into.
fn main() {
    let rt = Builder::new_current_thread()
        .enable_all() // turn on the I/O and timer drivers
        .build()
        .expect("Failed building the Runtime");
    rt.block_on(async {
        // One thread only, yet tokio::spawn still demands Send + 'static.
        let h = tokio::spawn(async {
            let name = std::thread::current().name().unwrap_or("?").to_string();
            println!("spawned task ran on: {name}"); // spawned task ran on: main
            1 + 2 + 3
        });
        println!("sum = {}", h.await.unwrap()); // sum = 6
    });
}
