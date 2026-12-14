// Lesson section 1: The GoF Observer and the borrow wall
// The subject owns its observers as Vec<Box<dyn Observer>>.

trait Observer {
    fn notify(&mut self, event: &str);
}

struct Logger {
    prefix: &'static str,
}

impl Observer for Logger {
    fn notify(&mut self, event: &str) {
        println!("{}: {event}", self.prefix);
    }
}

struct Subject {
    observers: Vec<Box<dyn Observer>>,
}

impl Subject {
    fn attach(&mut self, o: Box<dyn Observer>) {
        self.observers.push(o);
    }
    fn emit(&mut self, event: &str) {
        for o in &mut self.observers {
            o.notify(event);
        }
    }
}

fn main() {
    let mut s = Subject { observers: Vec::new() };
    s.attach(Box::new(Logger { prefix: "audit" }));
    s.attach(Box::new(Logger { prefix: "metrics" }));
    s.emit("saved");
}

// expect-stdout:
// audit: saved
// metrics: saved
