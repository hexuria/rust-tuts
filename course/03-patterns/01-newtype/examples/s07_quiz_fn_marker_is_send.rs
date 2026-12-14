// Lesson section 7: Phantom-typed IDs

use std::marker::PhantomData;
use std::rc::Rc;
use std::thread;

struct Id<T>(u64, PhantomData<fn() -> T>);

fn main() {
    let id: Id<Rc<String>> = Id(42, PhantomData);
    let h = thread::spawn(move || id.0 + 1);
    println!("{}", h.join().unwrap());
}

// expect-stdout:
// 43
