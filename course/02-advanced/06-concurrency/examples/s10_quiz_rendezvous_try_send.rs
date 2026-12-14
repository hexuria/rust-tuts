// Lesson section 10: Recap cheat sheet (final quiz)

use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::sync_channel::<&str>(0);
    println!("{:?}", tx.try_send("hi"));
    drop(rx);
    println!("{:?}", tx.try_send("hi"));
}

// expect-stdout:
// Err(TrySendError::Full(..))
// Err(TrySendError::Disconnected(..))
