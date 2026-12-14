// Overview lesson 8: Observer: callbacks, Weak and channels (exercise solution)

use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    for id in 0..3u32 {
        let tx = tx.clone();
        thread::spawn(move || tx.send(id * id).unwrap());
    }
    drop(tx); // without this, rx.iter() never ends
    let mut got: Vec<u32> = rx.iter().collect();
    got.sort();
    assert_eq!(got, [0, 1, 4]);
    println!("ok");
}

// expect-stdout:
// ok
