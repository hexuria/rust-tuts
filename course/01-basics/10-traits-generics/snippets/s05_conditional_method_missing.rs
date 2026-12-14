// Lesson section 5: the conditional method is missing when the bound does not hold
// expect-error: E0599

use std::fmt::Display;

struct Labeled<T> {
    label: String,
    value: T,
}

impl<T: Display> Labeled<T> {
    fn show(&self) -> String {
        format!("{}: {}", self.label, self.value)
    }
}

fn main() {
    let list = Labeled { label: String::from("list"), value: vec![1, 2] };
    println!("{}", list.show());   // error[E0599]: the method `show` exists ... but its trait bounds were not satisfied
}
