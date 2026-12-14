// Lesson section 3: Shared observers with Rc<RefCell<T>>
// A pull-style observer reads the subject during notify: RefCell panic.
// expect: panic

use std::cell::RefCell;
use std::rc::Rc;

trait Observer {
    fn notify(&mut self, price: f64);
}

#[derive(Default)]
struct Ticker {
    last: f64,
    observers: Vec<Rc<RefCell<dyn Observer>>>,
}

impl Ticker {
    fn tick(&mut self, price: f64) {
        self.last = price;
        for o in &self.observers {
            o.borrow_mut().notify(price);
        }
    }
}

// Pull style: the observer reads the subject when notified.
struct Spread {
    ticker: Rc<RefCell<Ticker>>,
}

impl Observer for Spread {
    fn notify(&mut self, price: f64) {
        let last = self.ticker.borrow().last; // ticker is mutably borrowed by tick()
        println!("{price} vs {last}");
    }
}

fn main() {
    let ticker = Rc::new(RefCell::new(Ticker::default()));
    let spread = Rc::new(RefCell::new(Spread { ticker: ticker.clone() }));
    ticker.borrow_mut().observers.push(spread);
    ticker.borrow_mut().tick(10.0);
}
