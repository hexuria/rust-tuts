// Lesson section 8: Errors as trait objects, and enum dispatch
// Exits with status 1 by design (main returns Err), so the checker only builds it.
// Run it by hand to see `Error: ParseIntError { kind: InvalidDigit }` on stderr.
// expect: exit-code 1

use std::error::Error;
fn main() -> Result<(), Box<dyn Error>> {
    let _n: i32 = "forty".parse()?;
    Ok(())
}
