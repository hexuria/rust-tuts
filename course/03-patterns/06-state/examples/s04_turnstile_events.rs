// Lesson section 4: Event-driven machines
// Event-driven turnstile: match (state, event) returning Result.

#![allow(dead_code)] // main never sends Kick
#[derive(Debug, Clone, PartialEq)]
enum State {
    Locked { coins: u32 },
    Unlocked,
    Broken,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Event {
    Coin,
    Push,
    Kick,
    Repair,
}

#[derive(Debug, PartialEq)]
struct InvalidTransition {
    from: State,
    event: Event,
}

const PRICE: u32 = 2;

impl State {
    fn next(self, event: Event) -> Result<State, InvalidTransition> {
        match (self, event) {
            (State::Locked { coins }, Event::Coin) if coins + 1 >= PRICE => Ok(State::Unlocked),
            (State::Locked { coins }, Event::Coin) => Ok(State::Locked { coins: coins + 1 }),
            (State::Unlocked, Event::Push) => Ok(State::Locked { coins: 0 }),
            (State::Unlocked, Event::Coin) => Ok(State::Unlocked),
            (State::Broken, Event::Repair) => Ok(State::Locked { coins: 0 }),
            (_, Event::Kick) => Ok(State::Broken),
            (from, event) => Err(InvalidTransition { from, event }),
        }
    }
}

fn main() {
    let events = [Event::Coin, Event::Push, Event::Coin, Event::Coin, Event::Push, Event::Repair];
    let mut state = State::Locked { coins: 0 };
    for ev in events {
        state = match state.next(ev) {
            Ok(next) => {
                println!("ok   {ev:?} -> {next:?}");
                next
            }
            Err(InvalidTransition { from, event }) => {
                println!("skip {event:?} in {from:?}");
                from
            }
        };
    }
}

// expect-stdout:
// ok   Coin -> Locked { coins: 1 }
// skip Push in Locked { coins: 1 }
// ok   Coin -> Unlocked
// ok   Coin -> Unlocked
// ok   Push -> Locked { coins: 0 }
// skip Repair in Locked { coins: 0 }
