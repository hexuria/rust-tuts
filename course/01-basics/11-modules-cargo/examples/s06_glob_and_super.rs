// Lesson section 6: glob imports, and `use super::*` in a child module

use std::cmp::max;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Color {
    Red,
    Green,
}

fn brightness(c: Color) -> u8 {
    match c {
        Color::Red => 76,
        Color::Green => 150,
    }
}

mod report {
    use super::*; // everything the parent has in scope: Color, brightness, max

    pub fn brightest() -> u8 {
        max(brightness(Color::Red), brightness(Color::Green))
    }
}

fn main() {
    use Color::*; // glob over the variants, handy inside a function
    let all = [Red, Green];
    println!("{all:?} {}", report::brightest()); // [Red, Green] 150
}

// expect-stdout:
// [Red, Green] 150
