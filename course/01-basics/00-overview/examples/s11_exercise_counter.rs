// Overview section 11: Modules, crates and Cargo (exercise solution, plus a main that uses it)

mod counter {
    pub struct Counter {
        count: u32,
    }

    impl Counter {
        pub fn new() -> Counter {
            Counter { count: 0 }
        }

        pub fn increment(&mut self) {
            self.count += 1;
        }

        pub fn get(&self) -> u32 {
            self.count
        }
    }
}

use counter::Counter;

fn main() {
    let mut c = Counter::new();
    c.increment();
    c.increment();
    println!("{}", c.get()); // 2
}

// expect-stdout:
// 2
