// Lesson section 8 quiz: the fix, derive Hash next to PartialEq and Eq

use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq, Hash)]
struct Point { x: i32, y: i32 }

fn main() {
    let mut seen = HashSet::new();
    seen.insert(Point { x: 1, y: 2 });
    seen.insert(Point { x: 1, y: 2 });
    println!("{}", seen.len()); // 1
}

// expect-stdout:
// 1
