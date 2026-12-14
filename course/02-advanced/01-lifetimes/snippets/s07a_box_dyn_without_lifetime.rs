// Lesson section 7: Trait object lifetimes and impl Trait capture
// expect-error: E0597
// `Holder` without `+ 'a`: `Box<dyn Display>` means `Box<dyn Display + 'static>`.

use std::fmt::Display;

struct Holder {
    items: Vec<Box<dyn Display>>,
}

fn main() {
    let name = String::from("borrowed");
    let mut h = Holder { items: Vec::new() };
    h.items.push(Box::new(42));
    h.items.push(Box::new(&name));
    println!("{}", h.items.len());
}
