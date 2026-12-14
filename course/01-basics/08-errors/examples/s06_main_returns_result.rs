// Lesson section 6: main returning Result<(), Box<dyn Error>>
// This program is meant to fail: missing.txt doesn't exist, so main returns Err,
// the runtime prints the error's Debug form to stderr and the exit status is 1.
// The checker only builds it. Run it yourself to see:
//   Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
// expect: exit-code 1

use std::error::Error;

fn check(age: i32) -> Result<i32, Box<dyn Error>> {
    if age < 0 {
        return Err("age cannot be negative".into());  // &str -> Box<dyn Error>
    }
    Ok(age)
}

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "42".parse()?;                       // ParseIntError, boxed
    check(n)?;
    let text = std::fs::read_to_string("missing.txt")?; // io::Error, boxed
    println!("{n} {text}");
    Ok(())
}
