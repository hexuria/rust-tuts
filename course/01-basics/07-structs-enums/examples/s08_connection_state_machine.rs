// Lesson section 8: modelling state with enums

use std::time::Instant;

#[derive(Debug)]
enum Connection {
    Disconnected,
    Connecting { attempt: u32 },
    Connected { session_id: u64, since: Instant },
    Failed { reason: String },
}

#[derive(Debug)]
enum Event { Dial, Accepted(u64), Timeout, Hangup }

impl Connection {
    // Consumes the old state and returns the new one: no stale state survives.
    fn on(self, ev: Event) -> Connection {
        use Connection::*;
        match (self, ev) {        // match on a tuple: (state, event)
            (Disconnected, Event::Dial) => Connecting { attempt: 1 },
            (Connecting { .. }, Event::Accepted(id)) => Connected { session_id: id, since: Instant::now() },
            (Connecting { attempt }, Event::Timeout) if attempt < 3 => Connecting { attempt: attempt + 1 },
            (Connecting { attempt }, Event::Timeout) => Failed { reason: format!("gave up after {attempt} attempts") },
            (Connected { .. }, Event::Hangup) => Disconnected,
            (state, _) => state,   // every other combination: ignore the event
        }
    }

    fn session_id(&self) -> Option<u64> {
        match self {
            Connection::Connected { session_id, .. } => Some(*session_id),
            _ => None,
        }
    }
}

fn main() {
    let mut c = Connection::Disconnected;
    for ev in [Event::Dial, Event::Timeout, Event::Accepted(7)] {
        c = c.on(ev);
    }
    println!("{:?}", c.session_id());   // Some(7)
    c = c.on(Event::Hangup);
    println!("{:?}", c.session_id());   // None
    if let Connection::Failed { reason } = Connection::Disconnected.on(Event::Timeout) {
        println!("{reason}");           // not reached: Timeout while Disconnected is ignored
    }
}

// expect-stdout:
// Some(7)
// None
