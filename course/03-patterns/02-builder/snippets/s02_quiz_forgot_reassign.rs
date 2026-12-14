// Lesson section 2: Owned vs borrowed builders
// expect-error: E0382

#[derive(Debug, Default)]
struct Builder { retries: u32 }

impl Builder {
    fn retries(mut self, n: u32) -> Self { self.retries = n; self }
    fn build(self) -> u32 { self.retries }
}

fn main() {
    let b = Builder::default();
    b.retries(3);
    println!("{}", b.build());
}
