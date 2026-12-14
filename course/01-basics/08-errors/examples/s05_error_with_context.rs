// Lesson section 5: variants with context, built with map_err

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Missing(String),
    BadNumber { key: String, source: ParseIntError },
    OutOfRange(u32),
}
// (Display and Error impls as above; source() returns Some(source) for BadNumber)
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Missing(key) => write!(f, "missing key `{key}`"),
            ConfigError::BadNumber { key, .. } => write!(f, "`{key}` is not a number"),
            ConfigError::OutOfRange(n) => write!(f, "{n} is not a valid port"),
        }
    }
}
impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::BadNumber { source, .. } => Some(source),
            _ => None,
        }
    }
}

fn port(raw: Option<&str>) -> Result<u16, ConfigError> {
    let raw = raw.ok_or_else(|| ConfigError::Missing("port".into()))?;
    let n: u32 = raw.trim().parse().map_err(|e| ConfigError::BadNumber {
        key: "port".into(),
        source: e,
    })?;
    if n == 0 || n > 65535 {
        return Err(ConfigError::OutOfRange(n));
    }
    Ok(n as u16)
}

fn main() {
    println!("{:?}", port(Some(" 8080 ")));          // Ok(8080)
    for raw in [None, Some("eighty"), Some("70000")] {
        let e = port(raw).unwrap_err();
        match e.source() {
            Some(src) => println!("{e} (caused by: {src})"),
            None => println!("{e}"),
        }
    }
}

// expect-stdout:
// Ok(8080)
// missing key `port`
// `port` is not a number (caused by: invalid digit found in string)
// 70000 is not a valid port
