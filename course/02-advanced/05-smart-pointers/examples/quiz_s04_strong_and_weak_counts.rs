// Lesson section 4: Rc and Weak: shared ownership by counting

use std::rc::Rc;

fn main() {
    let a = Rc::new(0);
    let b = Rc::clone(&a);
    {
        let _c = Rc::clone(&b);
    }
    let w = Rc::downgrade(&a);
    println!("{} {}", Rc::strong_count(&a), Rc::weak_count(&a));
}

// expect-stdout:
// 2 1
