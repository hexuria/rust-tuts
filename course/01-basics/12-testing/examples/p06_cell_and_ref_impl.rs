// Primer: Before the exercises
// expect-stdout:
// 10 10
// 15 15

use std::cell::Cell;

trait Clock {
    fn now(&self) -> u64;
}

// A shared reference to any clock is a clock: (**self) goes from &&C to C.
// ?Sized lets C be a trait object too, so &dyn Clock is a Clock.
impl<C: Clock + ?Sized> Clock for &C {
    fn now(&self) -> u64 {
        (**self).now()
    }
}

struct FakeClock {
    now: Cell<u64>,
}

impl FakeClock {
    fn advance(&self, secs: u64) {
        // &self is enough: Cell lets us replace the Copy value inside.
        self.now.set(self.now.get() + secs);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> u64 {
        self.now.get()
    }
}

struct Watcher<C: Clock> {
    clock: C,
}

fn main() {
    let fake = FakeClock { now: Cell::new(10) };
    let by_ref = Watcher { clock: &fake }; // Watcher<&FakeClock>
    let by_dyn: Watcher<&dyn Clock> = Watcher { clock: &fake };
    println!("{} {}", by_ref.clock.now(), by_dyn.clock.now()); // 10 10
    fake.advance(5); // allowed while both watchers still borrow `fake`
    println!("{} {}", by_ref.clock.now(), by_dyn.clock.now()); // 15 15
}
