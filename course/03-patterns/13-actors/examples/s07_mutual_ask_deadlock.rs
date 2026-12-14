// Lesson section 7: Actor or Arc<Mutex<T>>, and the pitfalls
// Two actors that ask each other synchronously wait on each other.
// The asks here give up after 300 ms so the example terminates.

use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const PATIENCE: Duration = Duration::from_millis(300);

enum Msg {
    Connect(Sender<Msg>), // learn the peer's address
    Name(SyncSender<String>), // answer with your name
    Greet(SyncSender<String>), // ask the peer for a handshake, then answer
    Handshake(SyncSender<String>), // ask the peer for its name, then answer
    Shutdown,
}

/// A synchronous ask from inside a handler, with a timeout.
fn ask_name(peer: &Sender<Msg>) -> Option<String> {
    let (r, reply) = mpsc::sync_channel(1);
    peer.send(Msg::Name(r)).ok()?;
    reply.recv_timeout(PATIENCE).ok()
}

fn ask_handshake(peer: &Sender<Msg>) -> Option<String> {
    let (r, reply) = mpsc::sync_channel(1);
    peer.send(Msg::Handshake(r)).ok()?;
    reply.recv_timeout(PATIENCE).ok()
}

fn spawn(name: &'static str) -> (Sender<Msg>, JoinHandle<()>) {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let mut peer: Option<Sender<Msg>> = None;
        for msg in rx {
            match msg {
                Msg::Connect(p) => peer = Some(p),
                Msg::Name(reply) => {
                    let _ = reply.send(name.to_string());
                }
                // While a handler waits, this actor is not reading its mailbox.
                Msg::Greet(reply) => {
                    let answer = match peer.as_ref().and_then(ask_handshake) {
                        Some(text) => format!("{name} got: {text}"),
                        None => format!("{name}: no answer from peer within 300 ms"),
                    };
                    let _ = reply.send(answer);
                }
                Msg::Handshake(reply) => {
                    let answer = match peer.as_ref().and_then(ask_name) {
                        Some(peer_name) => format!("{name} meets {peer_name}"),
                        None => format!("{name}: no answer from peer within 300 ms"),
                    };
                    let _ = reply.send(answer);
                }
                Msg::Shutdown => break,
            }
        }
    });
    (tx, handle)
}

fn main() {
    let (a, ja) = spawn("A");
    let (b, jb) = spawn("B");
    a.send(Msg::Connect(b.clone())).unwrap(); // A holds B's Sender...
    b.send(Msg::Connect(a.clone())).unwrap(); // ...and B holds A's: a cycle

    // A plain ask from outside works.
    let (r, rx) = mpsc::sync_channel(1);
    a.send(Msg::Name(r)).unwrap();
    println!("asked A directly: {}", rx.recv().unwrap());

    // A asks B, and B (inside that handler) asks A, but A is busy waiting for B.
    let (r, rx) = mpsc::sync_channel(1);
    a.send(Msg::Greet(r)).unwrap();
    println!("{}", rx.recv().unwrap());

    // Dropping our Senders would not end the actors: each holds the other's.
    a.send(Msg::Shutdown).unwrap();
    b.send(Msg::Shutdown).unwrap();
    ja.join().unwrap();
    jb.join().unwrap();
    println!("both stopped");
}

// expect-stdout:
// asked A directly: A
// A: no answer from peer within 300 ms
// both stopped
