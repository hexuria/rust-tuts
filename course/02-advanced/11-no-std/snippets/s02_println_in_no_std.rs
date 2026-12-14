// Lesson section 2: println! does not exist without std
// expect-error
#![no_std]

pub fn greet(name: &str) -> usize {
    println!("hello, {name}");
    name.len()
}
