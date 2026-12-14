// expect-error: E0382
// Lesson section 8: quiz. A `self` method consumes the receiver.

struct Counter { n: u32 }

impl Counter {
    fn into_inner(self) -> u32 { self.n }
}

fn main() {
    let c = Counter { n: 1 };
    let a = c.into_inner();
    let b = c.into_inner();
}
