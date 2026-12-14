// Lesson section 8: Methods, a preview

struct Counter { n: u32 }

impl Counter {
    fn new() -> Self { Counter { n: 0 } }      // associated fn
    fn get(&self) -> u32 { self.n }           // reads
    fn bump(&mut self) { self.n += 1; }        // mutates
    fn into_inner(self) -> u32 { self.n }     // consumes
}

fn main() {
    let mut c = Counter::new();
    c.bump();                    // auto-borrows &mut c
    Counter::bump(&mut c);      // the same call, spelled out
    println!("{}", c.get());    // 2
    let n = c.into_inner();     // c is moved; using it after this is E0382
    println!("{n}");            // 2
}

// expect-stdout:
// 2
// 2
