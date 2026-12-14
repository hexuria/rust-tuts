// Lesson section 7: implementing Iterator for your own type

struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32;                       // what next() yields

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

fn main() {
    let mut c = Counter::new();
    println!("{:?} {:?}", c.next(), c.next());     // Some(1) Some(2)

    for n in Counter::new() {                       // for loops call next() for you
        print!("{n} ");
    }
    println!();                                     // 1 2 3 4 5

    let v: Vec<u32> = Counter::new().collect();
    println!("{v:?}");                              // [1, 2, 3, 4, 5]
}

// expect-stdout:
// Some(1) Some(2)
// 1 2 3 4 5 
// [1, 2, 3, 4, 5]
