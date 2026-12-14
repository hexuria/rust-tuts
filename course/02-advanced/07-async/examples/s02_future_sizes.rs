// Lesson section 2: async fn as a state machine

use std::mem::size_of_val;

async fn tick() {}

async fn small() {
    tick().await;
}

async fn held() -> u8 {
    let buf = [0u8; 1024];
    tick().await;          // buf is alive across this await
    buf[0]
}

async fn not_held() -> u8 {
    let first = {
        let buf = [0u8; 1024];
        buf[0]             // buf dies before the await
    };
    tick().await;
    first
}

fn main() {
    println!("small:    {}", size_of_val(&small()));
    println!("held:     {}", size_of_val(&held()));
    println!("not_held: {}", size_of_val(&not_held()));
    println!("tick:     {}", size_of_val(&tick()));
}

// expect-stdout:
// small:    2
// held:     1026
// not_held: 3
// tick:     1
