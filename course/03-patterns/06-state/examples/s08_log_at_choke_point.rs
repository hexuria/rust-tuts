// Lesson section 8: Testing and debugging state machines
// Log variant changes at one choke point with mem::discriminant.

#![allow(dead_code)] // `peer` is only read through Debug
use std::mem::{self, discriminant};

#[derive(Debug, Default)]
enum Conn {
    #[default]
    Idle,
    Connecting { attempt: u32 },
    Connected { peer: String },
}

#[derive(Debug)]
enum Ev { Dial, Accept(String), Drop }

struct Machine { state: Conn, changes: u32 }

impl Machine {
    fn handle(&mut self, ev: Ev) {
        let before = format!("{:?}", self.state);
        let old = mem::take(&mut self.state);
        let old_kind = discriminant(&old);
        self.state = match (old, ev) {
            (Conn::Idle, Ev::Dial) => Conn::Connecting { attempt: 1 },
            (Conn::Connecting { attempt }, Ev::Dial) => Conn::Connecting { attempt: attempt + 1 },
            (Conn::Connecting { .. }, Ev::Accept(peer)) => Conn::Connected { peer },
            (_, Ev::Drop) => Conn::Idle,
            (s, ev) => {
                println!("  ignored {ev:?} in {s:?}");
                s
            }
        };
        if discriminant(&self.state) != old_kind {
            self.changes += 1;
            println!("{before} => {:?}", self.state);
        }
    }
}

fn main() {
    let mut m = Machine { state: Conn::Idle, changes: 0 };
    for ev in [Ev::Dial, Ev::Dial, Ev::Accept("10.0.0.7".into()), Ev::Dial, Ev::Drop] {
        m.handle(ev);
    }
    println!("{} state changes", m.changes);
}

// expect-stdout:
// Idle => Connecting { attempt: 1 }
// Connecting { attempt: 2 } => Connected { peer: "10.0.0.7" }
//   ignored Dial in Connected { peer: "10.0.0.7" }
// Connected { peer: "10.0.0.7" } => Idle
// 3 state changes
