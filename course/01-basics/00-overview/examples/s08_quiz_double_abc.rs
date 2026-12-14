// Overview section 8: Option, Result and the ? operator (quiz: what does double("abc") return?)

use std::num::ParseIntError;

fn double(s: &str) -> Result<i32, ParseIntError> {
    let n: i32 = s.trim().parse()?;   // on Err, return it now
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("abc"));   // Err(ParseIntError { kind: InvalidDigit })
}

// expect-stdout:
// Err(ParseIntError { kind: InvalidDigit })
