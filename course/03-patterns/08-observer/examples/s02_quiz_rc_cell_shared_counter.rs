// Lesson section 2: Callback lists: Vec<Box<dyn FnMut>>
// Quiz: sharing a counter with a 'static callback through Rc<Cell>.

use std::cell::Cell;
use std::rc::Rc;

struct EventBus {
    handlers: Vec<Box<dyn FnMut(&str)>>,
}

impl EventBus {
    fn subscribe(&mut self, f: impl FnMut(&str) + 'static) {
        self.handlers.push(Box::new(f));
    }
    fn publish(&mut self, e: &str) {
        for h in &mut self.handlers {
            h(e);
        }
    }
}

fn main() {
    let mut bus = EventBus { handlers: Vec::new() };
    let count = Rc::new(Cell::new(0));
    let c = Rc::clone(&count);
    bus.subscribe(move |_| c.set(c.get() + 1));
    bus.publish("a");
    bus.publish("b");
    println!("{}", count.get());
}

// expect-stdout:
// 2
