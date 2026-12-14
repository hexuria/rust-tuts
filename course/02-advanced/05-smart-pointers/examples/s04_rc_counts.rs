// Lesson section 4: Rc and Weak: shared ownership by counting

use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("shared"));
    println!("after new: {}", Rc::strong_count(&a));
    let b = Rc::clone(&a);
    println!("after clone: {}", Rc::strong_count(&a));
    {
        let c = Rc::clone(&a);
        println!("inner scope: {} {}", Rc::strong_count(&c), Rc::ptr_eq(&a, &c));
    }
    println!("after scope: {}", Rc::strong_count(&a));
    drop(b);
    println!("after drop(b): {}", Rc::strong_count(&a));
    println!("len via Deref: {}", a.len());
}

// expect-stdout:
// after new: 1
// after clone: 2
// inner scope: 3 true
// after scope: 2
// after drop(b): 1
// len via Deref: 6
