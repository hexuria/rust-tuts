// Lesson section 7: the associated type Item is required too
// expect-error: E0046

struct Counter {
    count: u32,
}

impl Iterator for Counter {        // error[E0046]: not all trait items implemented, missing: `Item`
    fn next(&mut self) -> Option<u32> {
        self.count += 1;
        Some(self.count)
    }
}

fn main() {}
