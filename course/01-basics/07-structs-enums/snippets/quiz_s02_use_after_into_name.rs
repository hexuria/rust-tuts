// Lesson section 2 quiz: using a value after a `self` method consumed it
// expect-error: E0382

struct Counter { name: String, count: u32 }

impl Counter {
    fn new(name: &str) -> Self { Self { name: name.to_string(), count: 0 } }
    fn get(&self) -> u32 { self.count }
    fn bump(&mut self) { self.count += 1; }
    fn into_name(self) -> String { self.name }
}

fn main() {
    let mut c = Counter::new("hits");
    let n = c.into_name();
    println!("{} {}", n, c.get());
}
