// Lesson section 7: Lazy and once-initialized cells

use std::cell::{Cell, OnceCell};

struct Report {
    raw: Vec<u32>,
    total: OnceCell<u32>,
    computed: Cell<u32>,
}

impl Report {
    fn total(&self) -> u32 {
        *self.total.get_or_init(|| {
            self.computed.set(self.computed.get() + 1);
            self.raw.iter().sum()
        })
    }
}

fn main() {
    let r = Report { raw: vec![1, 2, 3], total: OnceCell::new(), computed: Cell::new(0) };
    println!("{} {} {}", r.total(), r.total(), r.total());
    println!("init ran {} time(s)", r.computed.get());

    let cell: OnceCell<&str> = OnceCell::new();
    println!("get before: {:?}", cell.get());
    println!("set 1: {:?}", cell.set("first"));
    println!("set 2: {:?}", cell.set("second"));
    println!("get after: {:?}", cell.get());
}

// expect-stdout:
// 6 6 6
// init ran 1 time(s)
// get before: None
// set 1: Ok(())
// set 2: Err("second")
// get after: Some("first")
