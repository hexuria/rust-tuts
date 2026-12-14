// Lesson section 5: When does the receiving loop end? (non-blocking and timed receive)

use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError};
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();
    assert_eq!(rx.try_recv(), Err(TryRecvError::Empty));
    assert_eq!(
        rx.recv_timeout(Duration::from_millis(10)),
        Err(RecvTimeoutError::Timeout)
    );
    tx.send(1).unwrap();
    drop(tx);
    assert_eq!(rx.recv(), Ok(1)); // buffered values still arrive after disconnect
    assert!(rx.recv().is_err()); // then RecvError
    assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));

    let (tx, rx) = mpsc::channel::<i32>();
    drop(rx);
    let err = tx.send(5).unwrap_err();
    assert_eq!(err.0, 5); // the value comes back to you
    println!("ok");
}

// expect-stdout:
// ok
