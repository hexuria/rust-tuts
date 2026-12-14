// Lesson section 7: Actor or Arc<Mutex<T>>, and the pitfalls
// The fix: never block inside a handler. Send the request with your own address,
// keep the pending reply in your state, and finish when the answer arrives as a message.

use std::sync::mpsc::{self, Sender, SyncSender};
use std::thread::{self, JoinHandle};

enum Msg {
    Connect(Sender<Msg>),
    Greet(SyncSender<String>), // from outside
    WhoAreYou { reply_to: Sender<Msg> }, // peer to peer: a tell, not an ask
    IAm(&'static str), // the answer, as an ordinary message
    Shutdown,
}

fn spawn(name: &'static str) -> (Sender<Msg>, JoinHandle<()>) {
    let (tx, rx) = mpsc::channel();
    let me = tx.clone(); // our own address, to hand out as reply_to
    let handle = thread::spawn(move || {
        let mut peer: Option<Sender<Msg>> = None;
        let mut pending: Vec<SyncSender<String>> = Vec::new();
        for msg in rx {
            match msg {
                Msg::Connect(p) => peer = Some(p),
                Msg::Greet(reply) => {
                    pending.push(reply); // answer later
                    if let Some(p) = &peer {
                        let _ = p.send(Msg::WhoAreYou { reply_to: me.clone() });
                    }
                }
                Msg::WhoAreYou { reply_to } => {
                    let _ = reply_to.send(Msg::IAm(name));
                }
                Msg::IAm(peer_name) => {
                    for reply in pending.drain(..) {
                        let _ = reply.send(format!("{name} meets {peer_name}"));
                    }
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
    a.send(Msg::Connect(b.clone())).unwrap();
    b.send(Msg::Connect(a.clone())).unwrap();

    let (r, rx) = mpsc::sync_channel(1);
    a.send(Msg::Greet(r)).unwrap();
    println!("{}", rx.recv().unwrap());
    let (r, rx) = mpsc::sync_channel(1);
    b.send(Msg::Greet(r)).unwrap();
    println!("{}", rx.recv().unwrap());

    a.send(Msg::Shutdown).unwrap();
    b.send(Msg::Shutdown).unwrap();
    ja.join().unwrap();
    jb.join().unwrap();
}

// expect-stdout:
// A meets B
// B meets A
