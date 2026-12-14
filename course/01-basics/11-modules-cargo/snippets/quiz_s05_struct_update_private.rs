// Lesson section 5 quiz: struct update syntax still names the private fields
// expect-error: E0451

mod cfg {
    #[derive(Debug, Default)]
    pub struct Options {
        pub verbose: bool,
        retries: u32,
    }

    impl Options {
        pub fn retries(&self) -> u32 {
            self.retries
        }
    }
}

fn main() {
    let o = cfg::Options { verbose: true, ..Default::default() };
    println!("{} {}", o.verbose, o.retries());
}
