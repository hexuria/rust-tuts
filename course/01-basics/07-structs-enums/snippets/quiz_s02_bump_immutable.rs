// Lesson section 2 quiz: a &mut self method on an immutable binding
// expect-error: E0596

struct Counter { name: String, count: u32 }

impl Counter {
    fn new(name: &str) -> Self { Self { name: name.to_string(), count: 0 } }
    fn get(&self) -> u32 { self.count }
    fn bump(&mut self) { self.count += 1; }
    fn into_name(self) -> String { self.name }
}

fn main() {
    let c = Counter::new("hits");
    c.bump();
}
