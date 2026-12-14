// Lesson section 3: Shared observers with Rc<RefCell<T>>
// Shared observers as Rc<RefCell<dyn Observer>>.

use std::cell::RefCell;
use std::rc::Rc;

trait Observer {
    fn notify(&mut self, price: f64);
}

#[derive(Default)]
struct Stats {
    count: u32,
    max: f64,
}

impl Observer for Stats {
    fn notify(&mut self, price: f64) {
        self.count += 1;
        self.max = self.max.max(price);
    }
}

#[derive(Default)]
struct Ticker {
    observers: Vec<Rc<RefCell<dyn Observer>>>,
}

impl Ticker {
    fn attach(&mut self, o: Rc<RefCell<dyn Observer>>) {
        self.observers.push(o);
    }
    fn tick(&mut self, price: f64) {
        for o in &self.observers {
            o.borrow_mut().notify(price);
        }
    }
}

fn main() {
    let stats = Rc::new(RefCell::new(Stats::default()));
    let mut ticker = Ticker::default();
    // Rc<RefCell<Stats>> coerces to Rc<RefCell<dyn Observer>>
    ticker.attach(stats.clone());
    ticker.tick(10.0);
    ticker.tick(12.5);

    let s = stats.borrow();
    println!("{} ticks, max {}", s.count, s.max);
    println!("strong count: {}", Rc::strong_count(&stats));
}

// expect-stdout:
// 2 ticks, max 12.5
// strong count: 2
