// Lesson section 3: Shared observers with Rc<RefCell<T>>
// Quiz: Rc::clone(&stats) where Rc<RefCell<dyn Observer>> is expected: E0308.
// expect-error: E0308

use std::cell::RefCell;
use std::rc::Rc;

trait Observer {
    fn notify(&mut self, price: f64);
}

#[derive(Default)]
struct Stats {
    count: u32,
}

impl Observer for Stats {
    fn notify(&mut self, _: f64) {
        self.count += 1;
    }
}

fn attach(list: &mut Vec<Rc<RefCell<dyn Observer>>>, o: Rc<RefCell<dyn Observer>>) {
    list.push(o);
}

fn main() {
    let stats = Rc::new(RefCell::new(Stats::default()));
    let mut list = Vec::new();
    attach(&mut list, Rc::clone(&stats));
    println!("{}", Rc::strong_count(&stats));
}
