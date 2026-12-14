// Lesson section 7: Implementing your own iterators

struct Flicker {
    n: u32,
}

impl Iterator for Flicker {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.n += 1;
        if self.n % 2 == 0 { None } else { Some(self.n) }
    }
}

fn main() {
    let mut fused = Flicker { n: 0 }.fuse();
    let b = (fused.next(), fused.next(), fused.next());
    println!("{b:?}");
}

// expect-stdout:
// (Some(1), None, None)
