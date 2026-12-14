// Lesson section 03: Method resolution and name conflicts: the future-std hazard
// expect-warning: a method with this name may be added to the standard library in the future
// Same program as examples/s03_unstable_name_collision.rs; this file checks the lint.

trait IterExt: Iterator {
    fn intersperse(self, sep: Self::Item) -> Vec<Self::Item>
    where
        Self: Sized,
        Self::Item: Clone,
    {
        let mut out = Vec::new();
        for (i, x) in self.enumerate() {
            if i > 0 {
                out.push(sep.clone());
            }
            out.push(x);
        }
        out
    }
}

impl<I: Iterator> IterExt for I {}

fn main() {
    let v = [1, 2, 3].into_iter().intersperse(0);
    println!("{v:?}"); // [1, 0, 2, 0, 3]
}
