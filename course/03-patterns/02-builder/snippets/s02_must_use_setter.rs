// Lesson section 2: Owned vs borrowed builders
// expect-warning: unused return value

#[derive(Debug, Clone, Copy, Default)]
struct Opts { verbose: bool }

impl Opts {
    #[must_use]
    fn verbose(mut self, v: bool) -> Self { self.verbose = v; self }
}

fn main() {
    let o = Opts::default();
    o.verbose(true);
    println!("{o:?}");
}
