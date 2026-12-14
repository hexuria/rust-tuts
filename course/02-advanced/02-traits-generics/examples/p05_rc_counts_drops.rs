// Primer: Before the exercises
// expect-stdout:
// 2
// 1
// 1 true

use std::rc::Rc;

fn main() {
    let tracker = Rc::new(());
    let mut slot: Option<Rc<()>> = Some(Rc::clone(&tracker));
    println!("{}", Rc::strong_count(&tracker)); // 2

    // take() moves the value out and leaves None behind; no clone, no drop yet.
    let taken = slot.take();
    drop(taken); // now the clone is gone
    println!("{}", Rc::strong_count(&tracker)); // 1

    // as_ref turns &Option<T> into Option<&T>, so you can look without moving.
    let peek: Option<&Rc<()>> = slot.as_ref();
    println!("{} {}", Rc::strong_count(&tracker), peek.is_none()); // 1 true
}
