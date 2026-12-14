// Lesson section 6: The Deref temptation
// expect-error: E0277

use std::ops::Deref;

struct Scores(Vec<u32>);

impl Deref for Scores {
    type Target = Vec<u32>;
    fn deref(&self) -> &Vec<u32> { &self.0 }
}

fn main() {
    let s = Scores(vec![1, 2, 3]);
    println!("{}", s.iter().sum::<u32>());
    for x in s {
        println!("{x}");
    }
}
