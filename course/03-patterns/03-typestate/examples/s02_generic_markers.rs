// Lesson section 2: Separate types per state vs one generic type with markers

use std::marker::PhantomData;
use std::mem::size_of;

struct Closed;
struct Open;

struct Conn<S> {
    addr: String,
    _state: PhantomData<S>,
}

impl Conn<Closed> {
    fn new(addr: &str) -> Self {
        Conn { addr: addr.to_string(), _state: PhantomData }
    }
    fn open(self) -> Conn<Open> {
        println!("connecting to {}", self.addr);
        Conn { addr: self.addr, _state: PhantomData }
    }
}

impl Conn<Open> {
    fn send(&mut self, msg: &str) { println!("{} <- {msg}", self.addr); }
    fn close(self) -> Conn<Closed> {
        Conn { addr: self.addr, _state: PhantomData }
    }
}

fn main() {
    let c = Conn::new("db:5432");
    let mut c = c.open();       // connecting to db:5432
    c.send("SELECT 1");         // db:5432 <- SELECT 1
    let _c = c.close();

    println!("{}", size_of::<Closed>());            // 0
    println!("{}", size_of::<PhantomData<Open>>()); // 0
    println!("{}", size_of::<Conn<Open>>() == size_of::<String>()); // true
}

// expect-stdout:
// connecting to db:5432
// db:5432 <- SELECT 1
// 0
// 0
// true
