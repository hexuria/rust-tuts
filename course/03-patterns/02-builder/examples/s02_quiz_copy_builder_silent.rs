// Lesson section 2: Owned vs borrowed builders

#[derive(Debug, Clone, Copy, Default)]
struct Opts { verbose: bool, level: u8 }

impl Opts {
    fn verbose(mut self, v: bool) -> Self { self.verbose = v; self }
    fn level(mut self, l: u8) -> Self { self.level = l; self }
}

fn main() {
    let o = Opts::default().level(2);
    if o.level > 1 {
        o.verbose(true);
    }
    println!("{o:?}");
}

// expect-stdout:
// Opts { verbose: false, level: 2 }
