// Lesson section 4: Ergonomic setters
// expect-error: E0283

#[derive(Debug, Default)]
struct B { args: Vec<String> }

impl B {
    fn args<I, S>(mut self, it: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.args.extend(it.into_iter().map(Into::into));
        self
    }
}

fn main() {
    let b = B::default().args([]);
    println!("{b:?}");
}
