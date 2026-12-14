// Primer: Before the exercises
use std::ops::{Deref, DerefMut};

struct Slot {
    item: Option<String>,
}

impl Deref for Slot {
    type Target = String;
    fn deref(&self) -> &String {
        self.item.as_ref().expect("slot is filled")
    }
}

impl DerefMut for Slot {
    fn deref_mut(&mut self) -> &mut String {
        self.item.as_mut().expect("slot is filled")
    }
}

fn main() {
    let mut s = Slot { item: Some(String::from("conn")) };
    s.push_str("+used"); // auto-deref: Slot to String through DerefMut
    println!("{}", s.len()); // 9
    assert_eq!(*s, "conn+used"); // *s is the String itself
    assert_eq!(&*s, "conn+used"); // &*s is a &String
    let taken: Option<String> = s.item.take(); // moves the value out, leaves None
    println!("{taken:?} {:?}", s.item); // Some("conn+used") None
}

// expect-stdout:
// 9
// Some("conn+used") None
