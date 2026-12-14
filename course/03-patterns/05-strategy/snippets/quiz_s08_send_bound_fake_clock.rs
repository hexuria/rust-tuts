// Lesson section 8: Choosing an encoding
// expect-error: E0277

use std::cell::Cell;
trait Clock { fn now_secs(&self) -> u64; }
impl<F: Fn() -> u64> Clock for F { fn now_secs(&self) -> u64 { self() } }
struct Session<C: Clock + Send + 'static> { issued_at: u64, clock: C }
impl<C: Clock + Send + 'static> Session<C> {
    fn start_with(clock: C) -> Self { Session { issued_at: clock.now_secs(), clock } }
    fn age(&self) -> u64 { self.clock.now_secs() - self.issued_at }
}
fn main() {
    let now = Cell::new(1_000);
    let s = Session::start_with(|| now.get());
    now.set(1_030);
    println!("{}", s.age());
}
