// Lesson section 3: Methods per state with impl blocks

use std::marker::PhantomData;

struct Idle;
struct Open;
struct Busy;

// States in which sending is allowed.
trait CanSend {}
impl CanSend for Open {}
impl CanSend for Busy {}

struct Conn<S> {
    addr: String,
    sent: u32,
    _s: PhantomData<S>,
}

impl<S> Conn<S> {
    // Available in every state.
    fn addr(&self) -> &str { &self.addr }

    // Private helper used by transitions: same data, new state type.
    fn into_state<T>(self) -> Conn<T> {
        Conn { addr: self.addr, sent: self.sent, _s: PhantomData }
    }
}

impl Conn<Idle> {
    fn new(addr: &str) -> Self { Conn { addr: addr.into(), sent: 0, _s: PhantomData } }
    fn open(self) -> Conn<Open> { self.into_state() }
}

impl Conn<Open> {
    fn begin(self) -> Conn<Busy> { self.into_state() }
}

impl Conn<Busy> {
    fn end(self) -> Conn<Open> { self.into_state() }
}

impl<S: CanSend> Conn<S> {
    fn send(&mut self, msg: &str) {
        self.sent += 1;
        println!("[{}] #{} {msg}", self.addr, self.sent);
    }
}

fn main() {
    let mut c = Conn::new("db").open();
    c.send("ping");                 // [db] #1 ping
    let mut c = c.begin();
    c.send("INSERT");               // [db] #2 INSERT
    let c = c.end();
    println!("{} sent {}", c.addr(), c.sent); // db sent 2
}

// expect-stdout:
// [db] #1 ping
// [db] #2 INSERT
// db sent 2
