// Primer: Before the exercises
// expect-error: E0597
use std::cell::RefCell;

struct Guard<'a> {
    log: &'a RefCell<Vec<&'static str>>,
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push("guard");
    }
}

fn main() {
    let _g;
    let log = RefCell::new(Vec::new()); // declared after _g, so dropped before it
    _g = Guard { log: &log };
}
