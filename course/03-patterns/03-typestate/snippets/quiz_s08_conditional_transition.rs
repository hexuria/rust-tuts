// Lesson section 8: Costs and limits
// expect-error: E0308

use std::marker::PhantomData;

struct Closed;
struct Open;
struct Conn<S> { _s: PhantomData<S> }

impl Conn<Closed> {
    fn open(self) -> Conn<Open> { Conn { _s: PhantomData } }
}

fn main() {
    let eager = std::env::args().count() > 1;
    let mut c = Conn::<Closed> { _s: PhantomData };
    if eager {
        c = c.open();
    }
    let _ = c;
}
