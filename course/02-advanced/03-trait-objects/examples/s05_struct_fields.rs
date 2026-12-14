// Lesson section 5: impl Trait or Box<dyn Trait>

// Two ways to hold "some Logger" in a struct.
trait Logger {
    fn log(&mut self, msg: &str);
}

struct Memory(Vec<String>);
impl Logger for Memory {
    fn log(&mut self, msg: &str) { self.0.push(msg.to_string()); }
}

// Generic: the logger type is part of the service type. Zero-cost, but
// Service<Memory> and Service<Stdout> are different types.
struct Service<L: Logger> {
    logger: L,
}

// Dynamic: one Service type, the logger can be swapped at run time.
struct DynService {
    logger: Box<dyn Logger>,
}

impl<L: Logger> Service<L> {
    fn run(&mut self) { self.logger.log("generic"); }
}
impl DynService {
    fn run(&mut self) { self.logger.log("dyn"); }
}

fn main() {
    let mut s = Service { logger: Memory(vec![]) };
    s.run();
    assert_eq!(s.logger.0, vec!["generic"]);

    let mut d = DynService { logger: Box::new(Memory(vec![])) };
    d.run();
    println!("ok");
}

// expect-stdout:
// ok
