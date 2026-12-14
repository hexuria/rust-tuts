// Lesson section 2: impl blocks, receivers and associated functions

struct Counter { name: String, count: u32 }

impl Counter {
    fn new(name: &str) -> Self {            // associated function
        Self { name: name.to_string(), count: 0 }
    }
    fn get(&self) -> u32 { self.count }       // self: &Self, shared borrow
    fn bump(&mut self) { self.count += 1; }  // self: &mut Self, exclusive borrow
    fn into_name(self) -> String { self.name } // self: Self, consumes the value
}

fn main() {
    let mut c = Counter::new("hits");
    c.bump();                     // auto-ref: same as Counter::bump(&mut c)
    Counter::bump(&mut c);       // fully qualified call, identical meaning
    println!("{}", c.get());      // 2
    let name = c.into_name();     // c is moved; it can't be used after this
    println!("{name}");           // hits
}

// expect-stdout:
// 2
// hits
