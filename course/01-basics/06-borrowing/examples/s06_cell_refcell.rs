// Lesson section 6: interior mutability with Cell and RefCell

use std::cell::{Cell, RefCell};

fn main() {
    let hits = Cell::new(0);
    let (r1, r2) = (&hits, &hits);       // two shared refs...
    r1.set(r1.get() + 1);
    r2.set(r2.get() + 1);                // ...both mutate
    println!("{}", hits.get());          // 2

    let log = RefCell::new(Vec::new());
    log.borrow_mut().push("a");         // guard dropped at end of statement
    println!("{:?}", log.borrow());     // ["a"]
    // let g1 = log.borrow_mut(); let g2 = log.borrow_mut();  // panics: already borrowed
}

// expect-stdout:
// 2
// ["a"]
