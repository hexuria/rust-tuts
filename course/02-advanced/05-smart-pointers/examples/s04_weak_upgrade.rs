// Lesson section 4: Rc and Weak: shared ownership by counting

use std::rc::{Rc, Weak};

fn main() {
    let strong = Rc::new(5);
    let weak: Weak<i32> = Rc::downgrade(&strong);
    println!("strong {} weak {}", Rc::strong_count(&strong), Rc::weak_count(&strong));
    println!("upgrade: {:?}", weak.upgrade());
    println!("strong while upgraded temp alive: {}", weak.upgrade().map(|r| Rc::strong_count(&r)).unwrap());
    drop(strong);
    println!("after drop: {:?}", weak.upgrade());
    println!("weak.strong_count() = {}", weak.strong_count());
    let empty: Weak<i32> = Weak::new();
    println!("Weak::new upgrade: {:?}", empty.upgrade());
}

// expect-stdout:
// strong 1 weak 1
// upgrade: Some(5)
// strong while upgraded temp alive: 2
// after drop: None
// weak.strong_count() = 0
// Weak::new upgrade: None
