// Lesson section 3: Inside the vtable

use std::cell::RefCell;

thread_local! { static LOG: RefCell<Vec<&'static str>> = RefCell::new(Vec::new()); }

trait Named { fn name(&self) -> &'static str; }

struct A;
struct B;
impl Drop for A { fn drop(&mut self) { LOG.with(|l| l.borrow_mut().push("drop A")); } }
impl Drop for B { fn drop(&mut self) { LOG.with(|l| l.borrow_mut().push("drop B")); } }
impl Named for A { fn name(&self) -> &'static str { "A" } }
impl Named for B { fn name(&self) -> &'static str { "B" } }

fn main() {
    {
        let v: Vec<Box<dyn Named>> = vec![Box::new(A), Box::new(B)];
        assert_eq!(v[0].name(), "A");
        // Named has no drop method, but the vtable still carries drop glue
    }
    let log = LOG.with(|l| l.borrow().clone());
    println!("{log:?}");
    assert_eq!(log, vec!["drop A", "drop B"]);
}

// expect-stdout:
// ["drop A", "drop B"]
