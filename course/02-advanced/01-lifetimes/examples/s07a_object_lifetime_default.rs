// Lesson section 7: Trait object lifetimes and impl Trait capture

use std::fmt::Display;

struct Holder<'a> {
    items: Vec<Box<dyn Display + 'a>>, // without + 'a this would be 'static
}

fn describe(d: &dyn Display) -> String {
    d.to_string() // &'r dyn Display is &'r (dyn Display + 'r)
}

fn main() {
    let name = String::from("borrowed");
    let mut h = Holder { items: Vec::new() };
    h.items.push(Box::new(42));
    h.items.push(Box::new(&name)); // &String: Display, but not 'static
    let joined: Vec<String> = h.items.iter().map(|d| describe(d.as_ref())).collect();
    println!("{joined:?}");
}

// expect-stdout:
// ["42", "borrowed"]
