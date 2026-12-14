// Lesson section 4: Event-driven machines
// Quiz: the guarded arm after its unguarded twin is reported as unreachable (only a warning).
// expect-warning: unreachable pattern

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

