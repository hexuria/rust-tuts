// Lesson section 4: Sealed state traits

mod conn {
    use std::fmt;
    use std::marker::PhantomData;

    mod sealed {
        pub trait Sealed {}
    }

    pub trait State: sealed::Sealed {
        const NAME: &'static str;
        const CAN_SEND: bool;
    }

    pub struct Closed;
    pub struct Open;

    impl sealed::Sealed for Closed {}
    impl sealed::Sealed for Open {}

    impl State for Closed {
        const NAME: &'static str = "closed";
        const CAN_SEND: bool = false;
    }
    impl State for Open {
        const NAME: &'static str = "open";
        const CAN_SEND: bool = true;
    }

    pub struct Conn<S: State> {
        addr: String,
        _s: PhantomData<S>,
    }

    impl Conn<Closed> {
        pub fn new(addr: &str) -> Self { Conn { addr: addr.into(), _s: PhantomData } }
        pub fn open(self) -> Conn<Open> { Conn { addr: self.addr, _s: PhantomData } }
    }

    impl<S: State> Conn<S> {
        pub fn state_name(&self) -> &'static str { S::NAME }
    }

    // Debug without requiring S: Debug (see the quiz below).
    impl<S: State> fmt::Debug for Conn<S> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "Conn<{}>({})", S::NAME, self.addr)
        }
    }
}

use conn::{Conn, State};

fn report<S: State>(c: &Conn<S>) -> String {
    format!("{} (can send: {})", c.state_name(), S::CAN_SEND)
}

fn main() {
    let c = Conn::new("db");
    println!("{c:?} {}", report(&c)); // Conn<closed>(db) closed (can send: false)
    let c = c.open();
    println!("{c:?} {}", report(&c)); // Conn<open>(db) open (can send: true)
}

// expect-stdout:
// Conn<closed>(db) closed (can send: false)
// Conn<open>(db) open (can send: true)
