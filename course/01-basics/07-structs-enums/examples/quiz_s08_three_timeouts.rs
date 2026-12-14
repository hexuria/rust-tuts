// Lesson section 8 quiz: Dial, then three timeouts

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
enum Event { Dial, Accepted(u64), Timeout, Hangup }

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
    let mut d = Connection::Disconnected.on(Event::Dial);
    for _ in 0..3 { d = d.on(Event::Timeout); }
    println!("{d:?}");
}

// expect-stdout:
// Failed { reason: "gave up after 3 attempts" }
