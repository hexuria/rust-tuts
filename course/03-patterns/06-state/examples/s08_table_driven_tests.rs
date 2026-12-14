// Lesson section 8: Testing and debugging state machines
// Table-driven transition tests.

#[derive(Debug, Clone, PartialEq)]
enum State { Locked { coins: u32 }, Unlocked, Broken }

#[derive(Debug, Clone, Copy, PartialEq)]
enum Event { Coin, Push, Kick, Repair }

#[derive(Debug, PartialEq)]
struct Invalid { from: State, event: Event }

impl State {
    fn next(self, event: Event) -> Result<State, Invalid> {
        match (self, event) {
            (State::Locked { coins }, Event::Coin) if coins + 1 >= 2 => Ok(State::Unlocked),
            (State::Locked { coins }, Event::Coin) => Ok(State::Locked { coins: coins + 1 }),
            (State::Unlocked, Event::Push) => Ok(State::Locked { coins: 0 }),
            (State::Unlocked, Event::Coin) => Ok(State::Unlocked),
            (State::Broken, Event::Repair) => Ok(State::Locked { coins: 0 }),
            (_, Event::Kick) => Ok(State::Broken),
            (from, event) => Err(Invalid { from, event }),
        }
    }
}

// In a crate this is a #[test] fn inside #[cfg(test)] mod tests.
fn transition_table() {
    use Event::*;
    let locked0 = State::Locked { coins: 0 };
    let cases = [
        (locked0.clone(), Coin, Ok(State::Locked { coins: 1 })),
        (State::Locked { coins: 1 }, Coin, Ok(State::Unlocked)),
        (State::Unlocked, Push, Ok(locked0.clone())),
        (State::Unlocked, Kick, Ok(State::Broken)),
        (State::Broken, Repair, Ok(locked0.clone())),
        (locked0.clone(), Push, Err(Invalid { from: locked0.clone(), event: Push })),
        (State::Broken, Coin, Err(Invalid { from: State::Broken, event: Coin })),
    ];
    let n = cases.len();
    for (from, event, want) in cases {
        let got = from.clone().next(event);
        assert_eq!(got, want, "from {from:?} on {event:?}");
    }
    println!("{n} transitions ok");
}

fn main() {
    transition_table();
}

// expect-stdout:
// 7 transitions ok
