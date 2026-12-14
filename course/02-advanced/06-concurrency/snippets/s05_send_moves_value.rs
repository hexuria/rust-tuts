// Lesson section 5: Ownership moves with the message
// expect-error: E0382

use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();
    let report = vec![1, 2, 3];
    tx.send(report).unwrap();
    println!("{}", report.len());
    drop(rx);
}
