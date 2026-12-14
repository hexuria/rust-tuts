// Lesson section 8 quiz: a struct in a HashSet needs Hash
// expect-error: E0277

use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq)]
struct Point { x: i32, y: i32 }

fn main() {
    let mut seen = HashSet::new();
    seen.insert(Point { x: 1, y: 2 });
    println!("{}", seen.len());
}
