// Lesson section 4: ? on Result and on Option

use std::num::ParseIntError;

fn sum_two(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.trim().parse()?;   // Err returns immediately
    let y: i32 = b.trim().parse()?;
    Ok(x + y)
}

fn initials(full: &str) -> Option<String> {
    let mut parts = full.split_whitespace();
    let first = parts.next()?.chars().next()?;   // ? chains nicely
    let last = parts.next()?.chars().next()?;
    Some(format!("{first}{last}"))
}
// initials("Grace Hopper") == Some("GH"), initials("Cher") == None

fn main() {
    println!("{:?} {:?}", sum_two(" 2", "3 "), sum_two("2", "three"));
    println!("{:?} {:?}", initials("Grace Hopper"), initials("Cher"));
}

// expect-stdout:
// Ok(5) Err(ParseIntError { kind: InvalidDigit })
// Some("GH") None
