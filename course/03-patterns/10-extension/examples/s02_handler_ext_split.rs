// Lesson section 02: Blanket extension traits over a trait: splitting a trait into a core and an Ext

pub trait Handler {
    fn handle(&self, req: &str) -> String;
}

pub struct Prefixed<H> {
    inner: H,
    prefix: &'static str,
}

impl<H: Handler> Handler for Prefixed<H> {
    fn handle(&self, req: &str) -> String {
        format!("{}{}", self.prefix, self.inner.handle(req))
    }
}

pub trait HandlerExt: Handler {
    fn prefixed(self, prefix: &'static str) -> Prefixed<Self>
    where
        Self: Sized,
    {
        Prefixed { inner: self, prefix }
    }
}

impl<H: Handler + ?Sized> HandlerExt for H {}

struct Echo;

impl Handler for Echo {
    fn handle(&self, req: &str) -> String {
        req.to_string()
    }
}

fn main() {
    let h = Echo.prefixed("[a] ").prefixed("[b] ");
    println!("{}", h.handle("hi")); // [b] [a] hi

    let all: Vec<Box<dyn Handler>> = vec![Box::new(Echo), Box::new(Echo.prefixed("> "))];
    for x in &all {
        println!("{}", x.handle("ping")); // ping, then > ping
    }
}

// expect-stdout:
// [b] [a] hi
// ping
// > ping
