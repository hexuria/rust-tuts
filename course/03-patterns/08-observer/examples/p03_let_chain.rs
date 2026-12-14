// Primer: Before the exercises
enum Ev {
    Ping(u32),
    Hello,
}

fn follow_up(e: &Ev) -> Option<u32> {
    // A let chain: the pattern must match and the condition must hold
    if let Ev::Ping(n) = e
        && *n > 0
    {
        return Some(n - 1);
    }
    None
}

fn main() {
    for e in [Ev::Ping(2), Ev::Ping(0), Ev::Hello] {
        println!("{:?}", follow_up(&e)); // Some(1), then None, then None
    }
}

// expect-stdout:
// Some(1)
// None
// None
