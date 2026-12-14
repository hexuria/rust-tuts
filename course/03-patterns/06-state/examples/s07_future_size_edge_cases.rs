// Lesson section 7: Async functions and iterators: state machines rustc writes for you
// No await at all, and an argument stored twice.

use std::future::ready;
use std::mem::size_of_val;

async fn no_await() -> u8 {
    let buf = [7u8; 1024];
    buf[0]
}

async fn big_arg(x: [u8; 256]) -> u8 {
    ready(()).await;
    x[0]
}

fn main() {
    println!("no_await: {}", size_of_val(&no_await()));
    println!("big_arg: {}", size_of_val(&big_arg([0; 256])));
}

// expect-stdout:
// no_await: 1
// big_arg: 514
