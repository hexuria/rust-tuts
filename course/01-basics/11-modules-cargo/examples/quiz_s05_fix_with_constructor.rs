// Lesson section 5 quiz: the fix, a constructor inside the module
mod cfg {
    #[derive(Debug, Default)]
    pub struct Options {
        pub verbose: bool,
        retries: u32,
    }

    impl Options {
        pub fn verbose() -> Options {
            Options { verbose: true, ..Default::default() } // allowed here
        }

        pub fn retries(&self) -> u32 {
            self.retries
        }
    }
}

fn main() {
    let o = cfg::Options::verbose();
    println!("{} {}", o.verbose, o.retries()); // true 0
}

// expect-stdout:
// true 0
