// Lesson section 5: Returning and storing closures

struct Retry<F: Fn(u32) -> bool> {
    attempts: u32,
    check: F,
}

impl<F: Fn(u32) -> bool> Retry<F> {
    fn run(&self) -> Option<u32> {
        // `self.check(n)` is E0599: no method named `check` found
        (1..=self.attempts).find(|&n| (self.check)(n))
    }
}

fn main() {
    let r = Retry { attempts: 5, check: |n| n * n > 10 };
    assert_eq!(r.run(), Some(4));
}
