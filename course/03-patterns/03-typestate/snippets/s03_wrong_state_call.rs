// Lesson section 3: Methods per state with impl blocks
// expect-error: E0599

use std::marker::PhantomData;

struct Closed;
struct Open;

struct Conn<S> { addr: String, _s: PhantomData<S> }

impl Conn<Closed> {
    fn new(addr: &str) -> Self { Conn { addr: addr.to_string(), _s: PhantomData } }
}

impl Conn<Open> {
    fn send(&mut self, msg: &str) { println!("{} <- {msg}", self.addr); }
}

fn main() {
    let mut c = Conn::new("db:5432");
    c.send("hi");
}
