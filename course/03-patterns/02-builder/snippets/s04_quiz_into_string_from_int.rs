// Lesson section 4: Ergonomic setters
// expect-error: E0277

#[derive(Debug, Default)]
struct B { name: String }

impl B {
    fn name(mut self, n: impl Into<String>) -> Self { self.name = n.into(); self }
}

fn main() {
    let b = B::default().name(42);
    println!("{b:?}");
}
