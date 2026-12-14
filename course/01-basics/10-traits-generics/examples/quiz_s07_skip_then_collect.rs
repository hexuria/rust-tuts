// Lesson section 7 quiz: skip and collect on your own iterator

struct Counter {
    count: u32,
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
    let v: Vec<u32> = Counter { count: 2 }.skip(1).collect();
    println!("{v:?}");
}

// expect-stdout:
// [4, 5]
