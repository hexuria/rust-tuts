// Primer: Before the exercises
use std::cell::RefCell;

fn main() {
    let queue = RefCell::new(vec![1, 2]);

    // The RefMut returned by borrow_mut() is a temporary of the `while let`
    // scrutinee, so it stays alive for the whole loop body
    while let Some(x) = queue.borrow_mut().pop() {
        let free = queue.try_borrow_mut().is_ok();
        println!("while let: got {x}, free: {free}"); // got 2, then got 1, both with free: false
    }

    // Binding the value first ends the borrow at the semicolon
    queue.borrow_mut().extend([3, 4]);
    loop {
        let next = queue.borrow_mut().pop();
        let Some(x) = next else { break };
        let free = queue.try_borrow_mut().is_ok();
        println!("let + let-else: got {x}, free: {free}"); // got 4, then got 3, both with free: true
    }
}

// expect-stdout:
// while let: got 2, free: false
// while let: got 1, free: false
// let + let-else: got 4, free: true
// let + let-else: got 3, free: true
