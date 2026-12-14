// Lesson section 5: bounds on an impl block give conditional methods

use std::fmt::Display;

struct Labeled<T> {
    label: String,
    value: T,
}

impl<T> Labeled<T> {                     // for every T
    fn new(label: &str, value: T) -> Self {
        Labeled { label: label.to_string(), value }
    }
}

impl<T: Display> Labeled<T> {            // only when T: Display
    fn show(&self) -> String {
        format!("{}: {}", self.label, self.value)
    }
}

fn main() {
    let price = Labeled::new("price", 9.5);
    println!("{}", price.show());        // price: 9.5

    let list = Labeled::new("list", vec![1, 2]);   // fine: `new` has no bound
    println!("{} {:?}", list.label, list.value);    // list [1, 2]
    // list.show();                     // error[E0599]: Vec<i32> is not Display
}

// expect-stdout:
// price: 9.5
// list [1, 2]
