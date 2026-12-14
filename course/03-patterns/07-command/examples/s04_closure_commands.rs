// Lesson section 4: Commands as boxed closures
// Commands as pairs of boxed FnMut closures.

use std::cell::Cell;
use std::rc::Rc;

struct ClosureCommand<T> {
    label: &'static str,
    run: Box<dyn FnMut(&mut T)>,
    undo: Box<dyn FnMut(&mut T)>,
}

fn main() {
    let mut volume = 5_i32;
    let mut history: Vec<ClosureCommand<i32>> = Vec::new();

    let step = 3;
    let mut louder = ClosureCommand {
        label: "louder",
        run: Box::new(move |v| *v += step),
        undo: Box::new(move |v| *v -= step),
    };
    (louder.run)(&mut volume); // a closure in a field is called as (x.field)(args)
    history.push(louder);
    println!("{volume}");

    // run and undo need to share "the value before muting": two closures, one cell
    let before = Rc::new(Cell::new(0));
    let saved = Rc::clone(&before);
    let mut mute = ClosureCommand {
        label: "mute",
        run: Box::new(move |v| {
            saved.set(*v);
            *v = 0;
        }),
        undo: Box::new(move |v| *v = before.get()),
    };
    (mute.run)(&mut volume);
    history.push(mute);
    println!("{volume}");

    while let Some(mut cmd) = history.pop() {
        (cmd.undo)(&mut volume);
        println!("undo {} -> {volume}", cmd.label);
    }
}

// expect-stdout:
// 8
// 0
// undo mute -> 8
// undo louder -> 5
