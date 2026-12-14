// Lesson section 6: Channels as observers
// Quiz: send to a dropped receiver returns the value.

use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();
    drop(rx);
    let r = tx.send(7);
    println!("{r:?}");
    if let Err(e) = r {
        println!("{e} / got back {}", e.0);
    }
}

// expect-stdout:
// Err(SendError { .. })
// sending on a closed channel / got back 7
