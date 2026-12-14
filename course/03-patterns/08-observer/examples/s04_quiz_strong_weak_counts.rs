// Lesson section 4: Weak references: letting observers die
// Quiz: strong and weak counts.

use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("observer"));
    let w = Rc::downgrade(&a);
    let w2 = w.clone();
    let strong = a.clone();
    print!("{} {} ", Rc::strong_count(&a), Rc::weak_count(&a));
    drop(a);
    print!("{} ", w.upgrade().is_some());
    drop(strong);
    println!("{} {}", w.upgrade().is_some(), w2.strong_count());
}

// expect-stdout:
// 2 2 true false 0
