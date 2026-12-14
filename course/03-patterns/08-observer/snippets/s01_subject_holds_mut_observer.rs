// Lesson section 1: The GoF Observer and the borrow wall
// A subject holding &mut observers locks them away: E0502.
// expect-error: E0502

trait Observer {
    fn notify(&mut self, e: &str);
}

struct Subject<'a> {
    observers: Vec<&'a mut dyn Observer>,
}

impl<'a> Subject<'a> {
    fn attach(&mut self, o: &'a mut dyn Observer) {
        self.observers.push(o);
    }
    fn emit(&mut self, e: &str) {
        for o in self.observers.iter_mut() {
            o.notify(e);
        }
    }
}

struct Counter {
    n: u32,
}

impl Observer for Counter {
    fn notify(&mut self, _: &str) {
        self.n += 1;
    }
}

fn main() {
    let mut c = Counter { n: 0 };
    let mut s = Subject { observers: Vec::new() };
    s.attach(&mut c);
    s.emit("a");
    println!("{}", c.n);
    s.emit("b");
}
