// Primer: Before the exercises
use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq)]
enum PolicyError {
    ZeroAttempts,
    DelayOrder { base: u64, max: u64 },
}

impl fmt::Display for PolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PolicyError::ZeroAttempts => write!(f, "attempts must be at least 1"),
            PolicyError::DelayOrder { base, max } => write!(f, "{base}ms exceeds {max}ms"),
        }
    }
}

impl Error for PolicyError {} // every method has a default body

fn check(base: u64, max: u64) -> Result<u64, PolicyError> {
    if base > max { Err(PolicyError::DelayOrder { base, max }) } else { Ok(base) }
}

fn run() -> Result<u64, Box<dyn Error>> {
    let a = check(10, 20)?; // PolicyError converts into Box<dyn Error> here
    let b = check(30, 20)?;
    Ok(a + b)
}

fn main() {
    let text: String = PolicyError::ZeroAttempts.to_string(); // ToString comes from Display
    println!("{text}"); // attempts must be at least 1
    assert_eq!(check(1, 2), Ok(1)); // needs PartialEq and Debug

    let boxed: Result<u64, Box<dyn Error>> = check(30, 20).map_err(Into::into);
    println!("{}", boxed.unwrap_err()); // 30ms exceeds 20ms
    if let Err(e) = run() {
        println!("run failed: {e}"); // run failed: 30ms exceeds 20ms
    }
}

// expect-stdout:
// attempts must be at least 1
// 30ms exceeds 20ms
// run failed: 30ms exceeds 20ms
