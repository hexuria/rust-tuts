// Lesson section 5: When does the receiving loop end? (quiz: this program hangs forever)
// expect: no-run

use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || tx.send(id).unwrap());
    }
    // forgot: drop(tx);
    let total: i32 = rx.iter().sum();
    println!("{total}");
}
