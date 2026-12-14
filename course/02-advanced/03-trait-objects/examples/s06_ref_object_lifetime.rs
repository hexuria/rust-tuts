// Lesson section 6: Object lifetimes and auto traits

use std::fmt::Display;

// &'a dyn Display means &'a (dyn Display + 'a): no 'static needed
fn show(x: &dyn Display) -> String { x.to_string() }

struct Holder<'a> {
    // default object lifetime here is 'a too
    item: &'a dyn Display,
}

fn main() {
    let s = String::from("local");
    let r: &str = &s;
    assert_eq!(show(&r), "local");
    let h = Holder { item: &r };
    assert_eq!(h.item.to_string(), "local");
    println!("ok");
}

// expect-stdout:
// ok
