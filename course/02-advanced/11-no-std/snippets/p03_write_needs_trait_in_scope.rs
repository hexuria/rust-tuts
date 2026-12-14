// Primer: Before the exercises
// expect-error: E0599

struct Counter {
    bytes: usize,
}

impl core::fmt::Write for Counter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.bytes += s.len();
        Ok(())
    }
}

fn main() {
    let mut c = Counter { bytes: 0 };
    let _ = write!(c, "{}", 12345); // write! calls c.write_fmt(..), a trait method
    println!("{}", c.bytes);
}
