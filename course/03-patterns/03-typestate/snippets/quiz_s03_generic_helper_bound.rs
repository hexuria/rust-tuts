// Lesson section 3: Methods per state with impl blocks
// expect-error: E0599

use std::marker::PhantomData;

struct Open;
struct Busy;
trait CanSend {}
impl CanSend for Open {}
impl CanSend for Busy {}

struct Conn<S> { sent: u32, _s: PhantomData<S> }

impl<S: CanSend> Conn<S> {
    fn send(&mut self, _msg: &str) { self.sent += 1; }
}

fn ping<S>(c: &mut Conn<S>) {
    c.send("ping");
}

fn main() {
    let mut c: Conn<Open> = Conn { sent: 0, _s: PhantomData };
    ping(&mut c);
    println!("{}", c.sent);
}
