// Lesson section 4: Temporaries, guards and the 2024 edition

use std::cell::RefCell;

fn len() -> usize {
    let c = RefCell::new(String::from("abc"));
    c.borrow().len()
}

fn main() {
    println!("{}", len()); // 3
}

// expect-stdout:
// 3
