// Lesson section 2: Trait bounds and where clauses (quiz)
// expect-error: E0599
// The quiz lines with the `Wrapper` from the section.

use std::fmt::Display;

struct Wrapper<T>(T);

impl<T: Display> Wrapper<T> {
    fn show(&self) -> String {
        format!("[{}]", self.0)
    }
}

fn main() {
    let v = Wrapper(vec![1, 2]);
    println!("{}", v.show());
}
