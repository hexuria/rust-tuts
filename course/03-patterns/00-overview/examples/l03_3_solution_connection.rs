// Overview lesson 3: Typestate (exercise solution)

use std::marker::PhantomData;

struct Disconnected;
struct Connected;
struct Conn<S> { sent: usize, _s: PhantomData<S> }

impl Conn<Disconnected> {
    fn new() -> Self { Conn { sent: 0, _s: PhantomData } }
    fn connect(self) -> Conn<Connected> { Conn { sent: self.sent, _s: PhantomData } }
}

impl Conn<Connected> {
    fn send(&mut self, msg: &str) -> usize { self.sent += msg.len(); self.sent }
    fn close(self) -> Conn<Disconnected> { Conn { sent: self.sent, _s: PhantomData } }
}

fn main() {
    let mut c = Conn::new().connect();
    assert_eq!(c.send("ping"), 4);
    assert_eq!(c.send("hello"), 9);
    let mut c = c.close().connect();
    assert_eq!(c.send("!"), 10);
    println!("ok");
}

// expect-stdout:
// ok
