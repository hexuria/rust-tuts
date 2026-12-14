// Lesson section 4: Event-driven machines
// Quiz: a guarded arm after its unguarded twin never runs (output).

#[derive(Debug)]
enum State { Locked { coins: u32 }, Unlocked }

fn coin(s: State) -> State {
    match s {
        State::Locked { coins } => State::Locked { coins: coins + 1 },
        State::Locked { coins } if coins + 1 >= 2 => State::Unlocked,
        State::Unlocked => State::Unlocked,
    }
}

fn main() {
    let s = coin(coin(coin(State::Locked { coins: 0 })));
    println!("{s:?}");
}

// expect-stdout:
// Locked { coins: 3 }
