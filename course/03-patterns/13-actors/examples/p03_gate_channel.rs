// Primer: Before the exercises
// expect-stdout:
// true
// false
use std::sync::mpsc;
use std::thread;

fn main() {
    // A channel of () used as a one-time gate. `recv` returns as soon as
    // either a signal arrives (Ok) or every Sender is gone (Err).
    let (gate, gate_rx) = mpsc::channel::<()>();
    let opened = thread::spawn(move || gate_rx.recv().is_ok());
    gate.send(()).unwrap();
    println!("{}", opened.join().unwrap()); // true

    let (gate, gate_rx) = mpsc::channel::<()>();
    let opened = thread::spawn(move || gate_rx.recv().is_ok());
    drop(gate); // never opened, but the waiting thread is released anyway
    println!("{}", opened.join().unwrap()); // false
}
