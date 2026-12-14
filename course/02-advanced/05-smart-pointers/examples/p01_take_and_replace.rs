// Primer: Before the exercises
use std::mem;

struct Slot {
    item: Option<String>,
    name: String,
}

fn main() {
    let mut s = Slot { item: Some("old".to_string()), name: "a".to_string() };
    let r = &mut s; // all we have is a &mut, like inside a method

    let taken = r.item.take(); // moves the value out, leaves None behind
    let old_name = mem::replace(&mut r.name, "b".to_string()); // leaves a new value
    let emptied = mem::take(&mut r.name); // leaves String::default()

    println!("{taken:?} {:?}", r.item); // Some("old") None
    println!("{old_name} {emptied} {:?}", r.name); // a b ""
}

// expect-stdout:
// Some("old") None
// a b ""
