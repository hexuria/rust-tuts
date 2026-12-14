// Lesson section 6: When the state is only known at runtime

use std::marker::PhantomData;

struct Closed;
struct Open;

struct Conn<S> { addr: String, _s: PhantomData<S> }

impl<S> Conn<S> {
    fn into_state<T>(self) -> Conn<T> { Conn { addr: self.addr, _s: PhantomData } }
}
impl Conn<Closed> {
    fn new(addr: &str) -> Self { Conn { addr: addr.into(), _s: PhantomData } }
    fn open(self) -> Conn<Open> { self.into_state() }
}
impl Conn<Open> {
    fn send(&self, msg: &str) -> String { format!("{} <- {msg}", self.addr) }
    fn close(self) -> Conn<Closed> { self.into_state() }
}

enum Cmd { Open, Close, Send(String) }

// The runtime boundary.
enum AnyConn {
    Closed(Conn<Closed>),
    Open(Conn<Open>),
}

impl AnyConn {
    fn name(&self) -> &'static str {
        match self { AnyConn::Closed(_) => "closed", AnyConn::Open(_) => "open" }
    }

    // A data-driven transition: consumes the enum, returns a new one.
    // On error the connection comes back unchanged.
    fn apply(self, cmd: &Cmd) -> Result<AnyConn, (AnyConn, String)> {
        match (self, cmd) {
            (AnyConn::Closed(c), Cmd::Open) => Ok(AnyConn::Open(c.open())),
            (AnyConn::Open(c), Cmd::Close) => Ok(AnyConn::Closed(c.close())),
            (AnyConn::Open(c), Cmd::Send(msg)) => {
                println!("{}", c.send(msg));
                Ok(AnyConn::Open(c))
            }
            (other, _) => {
                let err = format!("invalid command while {}", other.name());
                Err((other, err))
            }
        }
    }
}

fn main() {
    let mut pool = vec![
        AnyConn::Closed(Conn::new("a")),
        AnyConn::Open(Conn::new("b").open()),
    ];
    let cmds = [Cmd::Open, Cmd::Send("hello".into()), Cmd::Open, Cmd::Close];
    for cmd in &cmds {
        // Round-robin: take the first connection, put it back at the end.
        let conn = pool.remove(0);
        match conn.apply(cmd) {
            Ok(c) => pool.push(c),
            Err((c, e)) => {
                println!("error: {e}");
                pool.push(c);
            }
        }
    }
    let names: Vec<_> = pool.iter().map(AnyConn::name).collect();
    println!("{names:?}");
}

// expect-stdout:
// b <- hello
// error: invalid command while open
// ["open", "closed"]
