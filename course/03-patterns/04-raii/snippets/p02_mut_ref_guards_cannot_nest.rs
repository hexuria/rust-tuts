// Primer: Before the exercises
// expect-error: E0499

struct Depth<'a> {
    n: &'a mut usize,
}

impl<'a> Depth<'a> {
    fn enter(n: &'a mut usize) -> Depth<'a> {
        *n += 1;
        Depth { n }
    }
}

impl Drop for Depth<'_> {
    fn drop(&mut self) {
        *self.n -= 1;
    }
}

fn main() {
    let mut depth = 0;
    let _outer = Depth::enter(&mut depth);
    let _inner = Depth::enter(&mut depth);
}
