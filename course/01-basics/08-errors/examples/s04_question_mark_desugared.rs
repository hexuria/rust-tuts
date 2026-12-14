// Lesson section 4: roughly what `?` on a Result expands to
// (the match is the README block; the function around it gives it a context)

use std::num::ParseIntError;

fn double(s: &str) -> Result<i32, ParseIntError> {
    let expr = s.parse::<i32>();
    let v = match expr {
        Ok(v) => v,
        Err(e) => return Err(From::from(e)),   // note the From conversion
    };
    Ok(v * 2)
}

fn main() {
    println!("{:?}", double("21"));   // Ok(42)
    println!("{:?}", double("x"));    // Err(ParseIntError { kind: InvalidDigit })
}

// expect-stdout:
// Ok(42)
// Err(ParseIntError { kind: InvalidDigit })
