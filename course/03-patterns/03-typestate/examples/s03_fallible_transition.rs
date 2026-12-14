// Lesson section 3: Methods per state with impl blocks

#![allow(dead_code)]
use std::marker::PhantomData;

struct Closed;
struct Open;
struct Conn<S> { addr: String, _s: PhantomData<S> }

#[derive(Debug)]
struct ConnectError(String);

impl Conn<Closed> {
    fn new(addr: &str) -> Self { Conn { addr: addr.into(), _s: PhantomData } }

    fn open(self) -> Result<Conn<Open>, (Conn<Closed>, ConnectError)> {
        if self.addr.ends_with(":0") {
            let e = ConnectError(format!("bad port in {}", self.addr));
            return Err((self, e));
        }
        Ok(Conn { addr: self.addr, _s: PhantomData })
    }

    fn set_addr(mut self, addr: &str) -> Self { self.addr = addr.into(); self }
}

fn main() {
    let c = Conn::new("db:0");
    let open = match c.open() {
        Ok(o) => o,
        Err((closed, e)) => {
            println!("retrying after {e:?}"); // retrying after ConnectError("bad port in db:0")
            match closed.set_addr("db:5432").open() {
                Ok(o) => o,
                Err((_, e)) => panic!("second try failed: {e:?}"),
            }
        }
    };
    println!("open: {}", open.addr); // open: db:5432
}

// expect-stdout:
// retrying after ConnectError("bad port in db:0")
// open: db:5432
