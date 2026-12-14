// Lesson section 5: Sharing a receiver (`std::sync::mpmc` is unstable in 1.97)
// expect-error: E0658

use std::sync::mpmc;

fn main() {
    let (tx, rx) = mpmc::channel::<i32>();
    tx.send(1).unwrap();
    println!("{:?}", rx.recv());
}
