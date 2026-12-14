// Lesson section 3: the Result<T, E> API

use std::num::ParseIntError;

fn main() {
    // map: transform Ok, pass Err through untouched
    let d = "21".parse::<i32>().map(|n| n * 2);                // Ok(42)

    // map_err: transform Err, pass Ok through untouched
    let m: Result<i32, String> = "x".parse::<i32>()
        .map_err(|e| format!("bad number: {e}"));
    // Err("bad number: invalid digit found in string")

    // and_then: chain another fallible step with the same error type
    let sum: Result<i32, ParseIntError> = "7".parse::<i32>()
        .and_then(|a| "8".parse::<i32>().map(|b| a + b));     // Ok(15)

    // ok(): Result -> Option, discarding the error
    let o: Option<i32> = "nope".parse::<i32>().ok();          // None

    // unwrap_or_default: T::default() on Err (T must impl Default)
    let z: i32 = "nope".parse::<i32>().unwrap_or_default();     // 0

    // Display vs Debug of the error:
    println!("{}", "999".parse::<u8>().unwrap_err());  // number too large to fit in target type
    println!("{:?}", "abc".parse::<i32>());            // Err(ParseIntError { kind: InvalidDigit })

    println!("{d:?} {m:?} {sum:?} {o:?} {z}");
}

// expect-stdout:
// number too large to fit in target type
// Err(ParseIntError { kind: InvalidDigit })
// Ok(42) Err("bad number: invalid digit found in string") Ok(15) None 0
