// Lesson section 2: async fn as a state machine
// Quiz: arguments are stored in the future from the moment of the call.

use std::mem::size_of_val;

async fn arg_only(buf: [u8; 1024]) -> u8 {
    buf[0]
}

fn main() {
    println!("{}", size_of_val(&arg_only([0; 1024])));
}

// expect-stdout:
// 1025
