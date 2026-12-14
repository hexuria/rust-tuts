// Lesson section 1: What a closure really is

// What the compiler generates, written out by hand.
struct AddN<'a> {
    n: &'a i32, // captured by shared reference
}

impl<'a> AddN<'a> {
    // the real closure gets `impl Fn(i32) -> i32`, whose method takes &self
    fn call(&self, x: i32) -> i32 {
        x + *self.n
    }
}

fn main() {
    let n = 10;
    let add_n = |x: i32| x + n;
    let manual = AddN { n: &n };
    assert_eq!(add_n(1), 11);
    assert_eq!(manual.call(1), 11);
}
