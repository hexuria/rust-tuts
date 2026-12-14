// Lesson section 5: Blanket impls and coherence
// expect-error: E0117
// `Vec` is not fundamental, so `Vec<Local>` is not a local type.

use std::ops::Add;

struct Local(i32);

impl Add for Vec<Local> {
    type Output = Vec<Local>;
    fn add(mut self, rhs: Vec<Local>) -> Vec<Local> {
        self.extend(rhs);
        self
    }
}

fn main() {}
