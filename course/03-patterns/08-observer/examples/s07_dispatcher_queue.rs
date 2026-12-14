// Lesson section 7: Push vs pull, borrowed vs owned, and deferred notification
// Handlers return follow-up events; the dispatcher owns the queue.

#![allow(dead_code)]
use std::collections::VecDeque;

#[derive(Debug)]
enum Ev {
    OrderPlaced(u32),
    StockLow(&'static str),
    EmailSent(&'static str),
}

struct Dispatcher {
    handlers: Vec<Box<dyn FnMut(&Ev) -> Vec<Ev>>>,
}

impl Dispatcher {
    fn run(&mut self, first: Ev) -> Vec<Ev> {
        let mut queue = VecDeque::from([first]);
        let mut log = Vec::new();
        while let Some(ev) = queue.pop_front() {
            for h in &mut self.handlers {
                queue.extend(h(&ev));
            }
            log.push(ev);
        }
        log
    }
}

fn main() {
    let mut d = Dispatcher { handlers: Vec::new() };
    d.handlers.push(Box::new(|e| match e {
        Ev::OrderPlaced(n) if *n > 5 => vec![Ev::StockLow("widget")],
        _ => vec![],
    }));
    d.handlers.push(Box::new(|e| match e {
        Ev::StockLow(item) => vec![Ev::EmailSent(item)],
        _ => vec![],
    }));
    d.handlers.push(Box::new(|e| match e {
        Ev::OrderPlaced(_) => vec![Ev::EmailSent("customer")],
        _ => vec![],
    }));
    for ev in d.run(Ev::OrderPlaced(9)) {
        println!("{ev:?}");
    }
}

// expect-stdout:
// OrderPlaced(9)
// StockLow("widget")
// EmailSent("customer")
// EmailSent("widget")
