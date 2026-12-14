// Overview section 8: Option, Result and the ? operator (exercise solution, plus a main that calls it)

use std::num::ParseIntError;

fn sum_two(a: &str, b: &str) -> Result<i32, ParseIntError> {
    Ok(a.parse::<i32>()? + b.parse::<i32>()?)
}

fn main() {
    println!("{:?}", sum_two("2", "40"));    // Ok(42)
    println!("{:?}", sum_two("2", "x"));     // Err(ParseIntError { kind: InvalidDigit })
}

// expect-stdout:
// Ok(42)
// Err(ParseIntError { kind: InvalidDigit })
