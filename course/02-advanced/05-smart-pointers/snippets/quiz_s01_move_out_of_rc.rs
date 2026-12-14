// Lesson section 1: Box: an owning pointer with one special power
// expect-error: E0507

use std::rc::Rc;

fn main() {
    let r = Rc::new(String::from("shared"));
    let s: String = *r;
    println!("{s}");
}
