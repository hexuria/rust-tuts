// Lesson section 3: Shared observers with Rc<RefCell<T>>
// Release the subject's borrow before notifying.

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

// Takes the RefCell, not &mut Ticker, so it can control how long the borrow lasts.
fn tick(ticker: &RefCell<Ticker>, price: f64) {
    let observers = {
        let mut t = ticker.borrow_mut();
        t.last = price;
        t.observers.clone()
    }; // borrow of the ticker ends here
    for o in observers {
        o.borrow_mut().notify(price);
    }
}

struct Spread {
    ticker: Rc<RefCell<Ticker>>,
}

impl Observer for Spread {
    fn notify(&mut self, price: f64) {
        let last = self.ticker.borrow().last;
        println!("{price} vs {last}");
    }
}

fn main() {
    let ticker = Rc::new(RefCell::new(Ticker::default()));
    let spread = Rc::new(RefCell::new(Spread { ticker: ticker.clone() }));
    ticker.borrow_mut().observers.push(spread);
    tick(&ticker, 10.0);
    tick(&ticker, 11.0);
}

// expect-stdout:
// 10 vs 10
// 11 vs 11
