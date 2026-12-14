// Overview section 7: Async Rust (quiz)

async fn hello() { println!("hello"); }
#[tokio::main]
async fn main() {
    hello();
    println!("after");
}

// expect-stdout:
// after
