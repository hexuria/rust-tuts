// Primer: Before the exercises
use std::cell::Cell;

struct Gate {
    busy: Cell<bool>,
}

impl Gate {
    fn enter(&self, depth: u32) {
        // replace stores the new value and hands back the old one
        if self.busy.replace(true) {
            println!("depth {depth}: busy, queue it instead"); // depth 1: busy, queue it instead
            return;
        }
        println!("depth {depth}: running"); // depth 0: running
        self.enter(depth + 1); // a nested call through the same &self
        self.busy.set(false);
    }
}

fn main() {
    let gate = Gate {
        busy: Cell::new(false),
    };
    gate.enter(0);
    println!("busy afterwards: {}", gate.busy.get()); // busy afterwards: false
}

// expect-stdout:
// depth 0: running
// depth 1: busy, queue it instead
// busy afterwards: false
