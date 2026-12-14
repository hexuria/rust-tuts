// Lesson section 5 quiz: auto-ref still needs a mutable place
// expect-error: E0596

struct Counter { n: u32 }
impl Counter {
    fn inc(&mut self) { self.n += 1; }
}

fn main() {
    let c = Counter { n: 0 };
    c.inc();
}
