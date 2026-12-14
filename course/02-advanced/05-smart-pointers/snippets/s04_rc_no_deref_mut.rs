// Lesson section 4: Rc and Weak: shared ownership by counting
// expect-error: E0596

use std::rc::Rc;

fn main() {
    let v = Rc::new(vec![1, 2, 3]);
    v.push(4);
}
