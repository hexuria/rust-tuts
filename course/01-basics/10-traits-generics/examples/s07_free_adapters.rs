// Lesson section 7: one `next` method buys every adapter

struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32;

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
    let sum: u32 = Counter::new()
        .zip(Counter::new().skip(1))    // (1, 2), (2, 3), (3, 4), (4, 5)
        .map(|(a, b)| a * b)            // 2, 6, 12, 20
        .filter(|x| x % 3 == 0)         // 6, 12
        .sum();
    println!("{sum}");                                      // 18

    println!("{:?}", Counter::new().max());                  // Some(5)
    println!("{}", Counter::new().count());                  // 5
    let evens: Vec<u32> = Counter::new().filter(|n| n % 2 == 0).collect();
    println!("{evens:?}");                                   // [2, 4]
    println!("{:?}", Counter::new().position(|n| n == 4));   // Some(3)
}

// expect-stdout:
// 18
// Some(5)
// 5
// [2, 4]
// Some(3)
