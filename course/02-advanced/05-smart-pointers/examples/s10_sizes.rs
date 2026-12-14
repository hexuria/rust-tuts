// Lesson section 10: Recap cheat sheet
// The sizes in the cheat sheet table, on a 64-bit target.

use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::fmt::Debug;
use std::mem::size_of;
use std::rc::{Rc, Weak};

fn main() {
    println!("Box<i32> {}, Rc<i32> {}, Weak<i32> {}", size_of::<Box<i32>>(), size_of::<Rc<i32>>(), size_of::<Weak<i32>>());
    println!("Option<Box<i32>> {}, Option<Rc<i32>> {}", size_of::<Option<Box<i32>>>(), size_of::<Option<Rc<i32>>>());
    println!("Box<[i32]> {}, Box<str> {}, Box<dyn Debug> {}", size_of::<Box<[i32]>>(), size_of::<Box<str>>(), size_of::<Box<dyn Debug>>());
    println!("Cell<i32> {}", size_of::<Cell<i32>>());
    println!("RefCell<i32> {}, RefCell<u8> {}", size_of::<RefCell<i32>>(), size_of::<RefCell<u8>>());
    println!("OnceCell<i32> {}, Option<i32> {}", size_of::<OnceCell<i32>>(), size_of::<Option<i32>>());
    println!("Cow<str> {}, String {}", size_of::<Cow<'_, str>>(), size_of::<String>());
}

// expect-stdout:
// Box<i32> 8, Rc<i32> 8, Weak<i32> 8
// Option<Box<i32>> 8, Option<Rc<i32>> 8
// Box<[i32]> 16, Box<str> 16, Box<dyn Debug> 16
// Cell<i32> 4
// RefCell<i32> 16, RefCell<u8> 16
// OnceCell<i32> 8, Option<i32> 8
// Cow<str> 24, String 24
