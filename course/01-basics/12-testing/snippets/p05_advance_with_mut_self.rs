// Primer: Before the exercises
// expect-error: E0502

struct FakeClock {
    now: u64,
}

impl FakeClock {
    fn advance(&mut self, secs: u64) {
        self.now += secs;
    }
}

struct Session<C> {
    clock: C,
}

fn main() {
    let mut clock = FakeClock { now: 0 };
    let session = Session { clock: &clock };
    clock.advance(30); // error[E0502]: cannot borrow `clock` as mutable because it is also borrowed as immutable
    println!("{}", session.clock.now);
}
