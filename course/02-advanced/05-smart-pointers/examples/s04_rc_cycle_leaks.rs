// Lesson section 4: Rc and Weak: shared ownership by counting

use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    name: &'static str,
    next: RefCell<Option<Rc<Node>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

fn main() {
    {
        let a = Rc::new(Node { name: "a", next: RefCell::new(None) });
        let b = Rc::new(Node { name: "b", next: RefCell::new(Some(Rc::clone(&a))) });
        *a.next.borrow_mut() = Some(Rc::clone(&b)); // close the cycle
        println!("a strong = {}, b strong = {}", Rc::strong_count(&a), Rc::strong_count(&b));
    } // a and b go out of scope: each count drops from 2 to 1, never to 0
    println!("end of main: no drop lines above means both nodes leaked");
}

// expect-stdout:
// a strong = 2, b strong = 2
// end of main: no drop lines above means both nodes leaked
