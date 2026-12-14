// Lesson section 2: Trait bounds and where clauses

use std::fmt::Display;

struct Wrapper<T>(T);

impl<T> Wrapper<T> {
    fn get(&self) -> &T {
        &self.0
    }
}

impl<T: Display> Wrapper<T> {
    fn show(&self) -> String {
        format!("[{}]", self.0)
    }
}

impl<T> Wrapper<T> {
    fn twice(&self) -> (T, T)
    where
        T: Clone,
    {
        (self.0.clone(), self.0.clone())
    }
}

fn main() {
    let w = Wrapper(5);
    println!("{} {:?}", w.show(), w.twice()); // [5] (5, 5)
    let v = Wrapper(vec![1, 2]);
    println!("{:?} {:?}", v.get(), v.twice()); // [1, 2] ([1, 2], [1, 2])
}

// expect-stdout:
// [5] (5, 5)
// [1, 2] ([1, 2], [1, 2])
