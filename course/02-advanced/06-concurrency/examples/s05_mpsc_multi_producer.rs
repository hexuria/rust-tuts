// Lesson section 5: Message passing with channels

use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<String>();

    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            for j in 0..2 {
                tx.send(format!("w{id}-{j}")).unwrap();
            }
        });
    }
    drop(tx); // without this, the loop below never ends

    let mut got: Vec<String> = rx.iter().collect(); // arrival order may vary
    got.sort();
    println!("{got:?}");
    assert_eq!(got.len(), 6);
    assert_eq!(got[0], "w0-0");
}

// expect-stdout:
// ["w0-0", "w0-1", "w1-0", "w1-1", "w2-0", "w2-1"]
