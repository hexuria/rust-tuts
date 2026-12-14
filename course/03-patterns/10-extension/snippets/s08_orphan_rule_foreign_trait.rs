// Lesson section 08: Design guidelines: the orphan rule draws the line
// expect-error: E0117

use std::fmt;

struct Point(i32, i32);

impl fmt::Display for Vec<Point> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} points", self.len())
    }
}

fn main() {}
