// Lesson section 8: Choosing an encoding

use std::cell::Cell;
use std::time::{SystemTime, UNIX_EPOCH};

trait Clock {
    fn now_secs(&self) -> u64;
}

struct SystemClock;
impl Clock for SystemClock {
    fn now_secs(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
    }
}

// Any closure returning u64 is a clock too.
impl<F: Fn() -> u64> Clock for F {
    fn now_secs(&self) -> u64 { self() }
}

struct Session<C: Clock = SystemClock> {
    issued_at: u64,
    ttl: u64,
    clock: C,
}

impl Session {
    fn start(ttl: u64) -> Self { Session::start_with(ttl, SystemClock) }
}

impl<C: Clock> Session<C> {
    fn start_with(ttl: u64, clock: C) -> Self {
        Session { issued_at: clock.now_secs(), ttl, clock }
    }
    fn expired(&self) -> bool { self.clock.now_secs() >= self.issued_at + self.ttl }
}

fn main() {
    // Production: real clock, no annotations.
    let real = Session::start(3600);
    assert!(!real.expired());

    // Test: a fake clock we can move by hand. The closure borrows `now`.
    let now = Cell::new(1_000);
    let s = Session::start_with(60, || now.get());
    assert!(!s.expired());
    now.set(1_059);
    assert!(!s.expired());
    now.set(1_060);
    assert!(s.expired());
    println!("ok");
}

// expect-stdout:
// ok
