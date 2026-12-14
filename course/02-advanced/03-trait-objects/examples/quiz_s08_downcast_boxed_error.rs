// Lesson section 8: Errors as trait objects, and enum dispatch

use std::error::Error;
use std::num::ParseIntError;

fn parse_port(s: &str) -> Result<u16, Box<dyn Error + Send + Sync>> {
    let n: u16 = s.parse()?;
    if n == 0 {
        return Err("port must be non-zero".into());
    }
    Ok(n)
}

fn main() {
    let a = parse_port("http").unwrap_err();
    let b = parse_port("0").unwrap_err();
    println!(
        "{} {}",
        a.downcast_ref::<ParseIntError>().is_some(),
        b.downcast_ref::<ParseIntError>().is_some()
    );
}

// expect-stdout:
// true false
