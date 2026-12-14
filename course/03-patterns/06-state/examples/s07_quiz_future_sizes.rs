// Lesson section 7: Async functions and iterators: state machines rustc writes for you
// Quiz: only locals live across an await are stored in the future.

use std::future::ready;
use std::mem::size_of_val;

async fn held() -> u8 {
    let buf = [7u8; 1024];
    ready(()).await;
    buf[0] // buf is used after the await
}

async fn dropped() -> u8 {
    let first = {
        let buf = [7u8; 1024];
        buf[0]
    }; // buf is gone before the await
    ready(()).await;
    first
}

fn main() {
    println!("held: {} bytes", size_of_val(&held()));
    println!("dropped: {} bytes", size_of_val(&dropped()));
}

// expect-stdout:
// held: 1026 bytes
// dropped: 3 bytes
