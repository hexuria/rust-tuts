// Lesson section 7: Leaks are safe, so Drop is not a guarantee

#![allow(dead_code)]
use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::rc::Rc;

struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } }

struct Node {
    tag: N,
    next: RefCell<Option<Rc<Node>>>,
}

fn main() {
    // 1. mem::forget: safe, takes ownership, never runs drop
    std::mem::forget(N("forgotten"));

    // 2. Box::leak: gives you a &'static mut, on purpose
    let config: &'static mut String = Box::leak(Box::new(String::from("cfg")));
    config.push_str("!");
    println!("{config}");

    // 3. Rc cycle: each node keeps the other alive
    let a = Rc::new(Node { tag: N("a"), next: RefCell::new(None) });
    let b = Rc::new(Node { tag: N("b"), next: RefCell::new(Some(Rc::clone(&a))) });
    *a.next.borrow_mut() = Some(Rc::clone(&b));
    println!("counts {} {}", Rc::strong_count(&a), Rc::strong_count(&b));

    // 4. ManuallyDrop: opt out per value, opt back in with into_inner
    let kept = ManuallyDrop::new(N("manual"));
    let _skipped = ManuallyDrop::new(N("skipped"));
    let back: N = ManuallyDrop::into_inner(kept);
    drop(back);
    println!("end");
}

// expect-stdout:
// cfg!
// counts 2 2
// drop manual
// end
