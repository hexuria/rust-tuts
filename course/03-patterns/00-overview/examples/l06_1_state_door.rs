// Overview lesson 6: State machines

#[derive(Debug)]
enum Door { Open, Closed, Locked { code: u32 } }
enum Event { Push, Pull, Lock(u32), Unlock(u32) }

impl Door {
    fn next(self, e: Event) -> Door {
        match (self, e) {
            (Door::Closed, Event::Pull) => Door::Open,
            (Door::Open, Event::Push) => Door::Closed,
            (Door::Closed, Event::Lock(code)) => Door::Locked { code },
            (Door::Locked { code }, Event::Unlock(c)) if c == code => Door::Closed,
            (state, _) => state, // everything else is ignored
        }
    }
}

fn main() {
    let mut d = Door::Open;
    for e in [Event::Push, Event::Lock(42), Event::Unlock(7), Event::Unlock(42), Event::Pull] {
        d = d.next(e);
        println!("{d:?}"); // Closed, Locked { code: 42 }, Locked { code: 42 }, Closed, Open
    }
}

// expect-stdout:
// Closed
// Locked { code: 42 }
// Locked { code: 42 }
// Closed
// Open
