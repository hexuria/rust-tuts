// Lesson section 4: Sealed state traits
// expect-error: E0599

use std::marker::PhantomData;

struct Open;

#[derive(Clone)]
struct Conn<S> { id: u32, _s: PhantomData<S> }

fn main() {
    let c: Conn<Open> = Conn { id: 1, _s: PhantomData };
    let d = c.clone();
    println!("{}", d.id);
}
