// Lesson section 7: Real-world uses, must_use and Drop
// expect-error: E0509

use std::marker::PhantomData;

struct Open;
struct Closed;
struct Conn<S> { addr: String, _s: PhantomData<S> }

impl<S> Drop for Conn<S> {
    fn drop(&mut self) { println!("drop {}", self.addr); }
}

impl Conn<Closed> {
    fn open(self) -> Conn<Open> {
        Conn { addr: self.addr, _s: PhantomData }
    }
}

fn main() {}
