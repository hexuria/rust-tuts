// Overview section 8: Option, Result and the ? operator

use std::num::ParseIntError;

fn double(s: &str) -> Result<i32, ParseIntError> {
    let n: i32 = s.trim().parse()?;   // on Err, return it now
    Ok(n * 2)
}

fn main() {
    match double("21") {
        Ok(v) => println!("got {v}"),      // got 42
        Err(e) => println!("error: {e}"),
    }

    let nums = [3, 8, 1];
    if let Some(max) = nums.iter().max() {
        println!("max is {max}");
    }
}

// expect-stdout:
// got 42
// max is 8
