// Primer: Before the exercises
use std::marker::PhantomData;

struct Closed;
struct Open;

struct Door<S> {
    log: Vec<&'static str>,
    _s: PhantomData<S>,
}

impl<S> Door<S> {
    fn go<T>(mut self, step: &'static str) -> Door<T> {
        self.log.push(step);
        Door { log: self.log, _s: PhantomData }
    }
    fn log(&self) -> &[&'static str] {
        &self.log // &Vec<&str> coerces to &[&str]
    }
}

impl Door<Closed> {
    fn new() -> Self {
        Door { log: Vec::new(), _s: PhantomData }
    }
    fn open(self) -> Door<Open> {
        self.go("open") // T = Open, read from the return type
    }
}

fn main() {
    let d = Door::new().open(); // S = Closed: only Door<Closed> has `new`
    let d = d.go::<Closed>("close"); // nothing to infer T from, so name it
    assert_eq!(d.log(), ["open", "close"]);
    println!("{:?}", d.log()); // ["open", "close"]
}

// expect-stdout:
// ["open", "close"]
