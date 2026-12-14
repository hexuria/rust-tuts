// Lesson section 3: Shared observers with Rc<RefCell<T>>
// Quiz: an observer that re-emits through the subject panics.
// expect: panic

use std::cell::RefCell;
use std::rc::Rc;

trait Observer {
    fn notify(&mut self, price: f64);
}

#[derive(Default)]
struct Ticker {
    observers: Vec<Rc<RefCell<dyn Observer>>>,
}

impl Ticker {
    fn tick(&mut self, price: f64) {
        for o in &self.observers { o.borrow_mut().notify(price); }
    }
}

struct Rounder { ticker: Rc<RefCell<Ticker>> }

impl Observer for Rounder {
    fn notify(&mut self, price: f64) {
        println!("got {price}");
        if price.fract() != 0.0 {
            self.ticker.borrow_mut().tick(price.round());
        }
    }
}

fn main() {
    let ticker = Rc::new(RefCell::new(Ticker::default()));
    let r = Rc::new(RefCell::new(Rounder { ticker: ticker.clone() }));
    ticker.borrow_mut().observers.push(r);
    ticker.borrow_mut().tick(9.6);
}

// expect-stdout:
// got 9.6
