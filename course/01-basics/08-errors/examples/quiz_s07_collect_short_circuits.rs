// Lesson section 7 quiz: collecting into Result stops at the first Err

use std::num::ParseIntError;

fn parse_logged(s: &str) -> Result<i32, ParseIntError> {
    println!("parsing {s}");
    s.parse()
}

fn main() {
    let r: Result<Vec<i32>, _> = ["1", "x", "y"].iter().map(|s| parse_logged(s)).collect();
    println!("{r:?}");
}

// expect-stdout:
// parsing 1
// parsing x
// Err(ParseIntError { kind: InvalidDigit })
