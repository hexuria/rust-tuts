// Overview lesson 6: State machines (exercise solution)

#[derive(Debug, PartialEq, Clone, Copy)]
enum Turnstile { Locked, Unlocked }
#[derive(Clone, Copy)]
enum Event { Coin, Push }

fn run(events: &[Event]) -> (Turnstile, u32, u32) {
    let (mut state, mut passed, mut coins) = (Turnstile::Locked, 0, 0);
    for &e in events {
        state = match (state, e) {
            (Turnstile::Locked | Turnstile::Unlocked, Event::Coin) => { coins += 1; Turnstile::Unlocked }
            (Turnstile::Unlocked, Event::Push) => { passed += 1; Turnstile::Locked }
            (Turnstile::Locked, Event::Push) => Turnstile::Locked,
        };
    }
    (state, passed, coins)
}

fn main() {
    use Event::*;
    assert_eq!(run(&[Push, Coin, Push]), (Turnstile::Locked, 1, 1));
    assert_eq!(run(&[Coin, Coin, Push, Push]), (Turnstile::Locked, 1, 2));
    assert_eq!(run(&[Coin]), (Turnstile::Unlocked, 0, 1));
    println!("ok");
}

// expect-stdout:
// ok
