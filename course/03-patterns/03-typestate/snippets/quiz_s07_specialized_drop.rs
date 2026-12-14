// Lesson section 7: Real-world uses, must_use and Drop
// expect-error: E0366

use std::marker::PhantomData;

struct Open;
struct Closed;
struct Conn<S> { addr: String, _s: PhantomData<S> }

impl Drop for Conn<Open> {
    fn drop(&mut self) { println!("closing {}", self.addr); }
}

fn main() {
    let _c: Conn<Closed> = Conn { addr: "db".into(), _s: PhantomData };
}
