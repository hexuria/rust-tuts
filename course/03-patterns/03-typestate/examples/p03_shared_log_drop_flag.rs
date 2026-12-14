// Primer: Before the exercises
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

struct Inner {
    name: String,
    done: bool,
    log: Log,
}

impl Drop for Inner {
    fn drop(&mut self) {
        if !self.done {
            self.log.borrow_mut().push(format!("aborted {}", self.name));
        }
    }
}

fn commit(mut inner: Inner) {
    inner.done = true;
    inner.log.borrow_mut().push(format!("committed {}", inner.name));
} // inner is dropped here, sees done == true and records nothing

fn main() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    {
        let _a = Inner { name: "a".into(), done: false, log: Rc::clone(&log) };
        let b = Inner { name: "b".into(), done: false, log: Rc::clone(&log) };
        println!("{}", Rc::strong_count(&log)); // 3
        commit(b);
    } // _a is dropped here without a commit
    assert_eq!(*log.borrow(), ["committed b", "aborted a"]);
    println!("{:?}", log.borrow()); // ["committed b", "aborted a"]
}

// expect-stdout:
// 3
// ["committed b", "aborted a"]
