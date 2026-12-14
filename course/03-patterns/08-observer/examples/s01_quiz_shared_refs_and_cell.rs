// Lesson section 1: The GoF Observer and the borrow wall
// Quiz: shared references plus Cell.

use std::cell::Cell;

trait Observer {
    fn notify(&self, e: &str);
}

struct Counter {
    n: Cell<u32>,
}

impl Observer for Counter {
    fn notify(&self, _: &str) {
        self.n.set(self.n.get() + 1);
    }
}

struct Subject<'a> {
    observers: Vec<&'a dyn Observer>,
}

impl<'a> Subject<'a> {
    fn emit(&self, e: &str) {
        for o in &self.observers {
            o.notify(e);
        }
    }
}

fn main() {
    let c = Counter { n: Cell::new(0) };
    let s = Subject { observers: vec![&c, &c] };
    s.emit("a");
    print!("{} ", c.n.get());
    s.emit("b");
    println!("{}", c.n.get());
}

// expect-stdout:
// 2 4
