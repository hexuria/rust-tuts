// Lesson section 8: Errors as trait objects, and enum dispatch
// expect-stdout:
// invalid digit found in string
// port must be non-zero
// ["bad value for timeout", "invalid digit found in string"]

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

type BoxError = Box<dyn Error + Send + Sync + 'static>;

#[derive(Debug)]
struct ConfigError {
    key: String,
    source: ParseIntError,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad value for {}", self.key)
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

fn parse_port(s: &str) -> Result<u16, BoxError> {
    let n: u16 = s.parse()?; // ParseIntError -> BoxError via From
    if n == 0 {
        return Err("port must be non-zero".into()); // &str -> BoxError via From
    }
    Ok(n)
}

fn load(key: &str, raw: &str) -> Result<u32, BoxError> {
    let v = raw.parse::<u32>().map_err(|e| ConfigError { key: key.into(), source: e })?;
    Ok(v)
}

fn chain(e: &(dyn Error + 'static)) -> Vec<String> {
    let mut out = vec![e.to_string()];
    let mut cur = e.source();
    while let Some(inner) = cur {
        out.push(inner.to_string());
        cur = inner.source();
    }
    out
}

fn main() {
    assert_eq!(parse_port("8080").unwrap(), 8080);

    let e = parse_port("http").unwrap_err();
    assert!(e.downcast_ref::<ParseIntError>().is_some());
    println!("{e}");

    let e = parse_port("0").unwrap_err();
    assert!(e.downcast_ref::<ParseIntError>().is_none());
    println!("{e}");

    let e = load("timeout", "ten").unwrap_err();
    let lines = chain(&*e);
    println!("{lines:?}");
    assert_eq!(lines, vec!["bad value for timeout", "invalid digit found in string"]);

    // owned downcast hands back the concrete error
    let concrete: Box<ConfigError> = e.downcast::<ConfigError>().unwrap();
    assert_eq!(concrete.key, "timeout");

    // BoxError can cross threads because of Send + Sync
    let h = std::thread::spawn(|| parse_port("x").map_err(|e| e.to_string()));
    assert!(h.join().unwrap().is_err());
}
