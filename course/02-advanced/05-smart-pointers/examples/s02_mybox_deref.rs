// Lesson section 2: Deref and DerefMut: what makes a pointer feel like a pointer

use std::ops::{Deref, DerefMut};

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

fn greet(name: &str) {
    println!("hello, {name}");
}

fn main() {
    let mut m = MyBox::new(String::from("ferris"));
    greet(&m);                 // &MyBox<String> -> &String -> &str
    m.push_str("!");           // auto-deref through DerefMut
    *m = String::from("crab"); // *m is *DerefMut::deref_mut(&mut m)
    println!("{} {}", m.len(), *m);
    let s: &str = &m;
    println!("{s}");

    let bb = Box::new(MyBox::new(String::from("two levels")));
    greet(&bb);                // &Box<MyBox<String>> -> &MyBox<String> -> &String -> &str
}

// expect-stdout:
// hello, ferris
// 4 crab
// crab
// hello, two levels
