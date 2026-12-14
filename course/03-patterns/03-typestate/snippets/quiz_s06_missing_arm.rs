// Lesson section 6: When the state is only known at runtime
// expect-error: E0004

use std::marker::PhantomData;

struct Closed;
struct Open;
struct Conn<S> { _s: PhantomData<S> }

impl Conn<Closed> { fn open(self) -> Conn<Open> { Conn { _s: PhantomData } } }
impl Conn<Open> { fn close(self) -> Conn<Closed> { Conn { _s: PhantomData } } }

enum Cmd { Open, Close }
enum AnyConn { Closed(Conn<Closed>), Open(Conn<Open>) }

fn apply(c: AnyConn, cmd: Cmd) -> AnyConn {
    match (c, cmd) {
        (AnyConn::Closed(c), Cmd::Open) => AnyConn::Open(c.open()),
        (AnyConn::Open(c), Cmd::Close) => AnyConn::Closed(c.close()),
        (AnyConn::Open(c), Cmd::Open) => AnyConn::Open(c),
    }
}

fn main() {
    let c = apply(AnyConn::Closed(Conn { _s: PhantomData }), Cmd::Open);
    println!("{}", matches!(c, AnyConn::Open(_)));
}
