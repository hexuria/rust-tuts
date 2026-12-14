// Lesson section 6 quiz: a `use` at the crate root does not reach into child modules
// expect-error: E0425

use std::cmp::max;

mod scores {
    pub fn best(a: u32, b: u32) -> u32 {
        max(a, b)
    }
}

fn main() {
    println!("{}", max(1, 2));
    println!("{}", scores::best(3, 4));
}
