// Lesson section 6: RefCell: borrow checking at runtime

use std::cell::RefCell;
fn main() {
    let c = RefCell::new(5);
    let g = c.borrow_mut();
    match c.try_borrow() {
        Ok(v) => println!("got {v}"),
        Err(e) => println!("try_borrow failed: {e} / {e:?}"),
    }
    drop(g);
    let r = c.borrow();
    match c.try_borrow_mut() {
        Ok(_) => println!("got mut"),
        Err(e) => println!("try_borrow_mut failed: {e} / {e:?}"),
    }
    println!("still readable: {}", *r);
    drop(r);
    *c.borrow_mut() += 1;
    println!("{}", c.into_inner());
}

// expect-stdout:
// try_borrow failed: RefCell already mutably borrowed / BorrowError
// try_borrow_mut failed: RefCell already borrowed / BorrowMutError
// still readable: 5
// 6
