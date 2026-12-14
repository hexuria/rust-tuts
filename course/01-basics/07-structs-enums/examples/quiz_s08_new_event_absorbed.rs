// Lesson section 8 quiz: a new Event::Reset variant compiles without any new arm
// (the `(state, _)` catch-all absorbs it, so the event is silently ignored)

use std::time::Instant;

#[derive(Debug)]
#[allow(dead_code)]
enum Connection {
    Disconnected,
    Connecting { attempt: u32 },
    Connected { session_id: u64, since: Instant },
    Failed { reason: String },
}

#[derive(Debug)]
#[allow(dead_code)]
enum Event { Dial, Accepted(u64), Timeout, Hangup, Reset }

impl Connection {
    fn on(self, ev: Event) -> Connection {
        use Connection::*;
        match (self, ev) {
            (Disconnected, Event::Dial) => Connecting { attempt: 1 },
            (Connecting { .. }, Event::Accepted(id)) => Connected { session_id: id, since: Instant::now() },
            (Connecting { attempt }, Event::Timeout) if attempt < 3 => Connecting { attempt: attempt + 1 },
            (Connecting { attempt }, Event::Timeout) => Failed { reason: format!("gave up after {attempt} attempts") },
            (Connected { .. }, Event::Hangup) => Disconnected,
            (state, _) => state,
        }
    }
}

fn main() {
    let c = Connection::Disconnected.on(Event::Dial).on(Event::Reset);
    println!("{c:?}");
}

// expect-stdout:
// Connecting { attempt: 1 }
