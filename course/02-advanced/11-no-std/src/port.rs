//! Lesson sections 4, 6 and 8: a `no_std` parser whose error type implements
//! `core::error::Error`, a std-only conversion behind the `std` feature, and
//! unit tests that run on the host.

use core::fmt;
use core::num::ParseIntError;

/// Why a port number was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    /// The input was empty or only whitespace.
    Empty,
    /// The input is not a number from 0 to 65535.
    NotANumber(ParseIntError),
    /// Ports below 1024 are reserved.
    Reserved(u16),
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PortError::Empty => write!(f, "empty port"),
            PortError::NotANumber(_) => write!(f, "port is not a number"),
            PortError::Reserved(n) => write!(f, "port {n} is reserved"),
        }
    }
}

impl core::error::Error for PortError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            PortError::NotANumber(e) => Some(e),
            _ => None,
        }
    }
}

/// Parse a port number from 1024 to 65535, ignoring surrounding whitespace.
pub fn parse_port(s: &str) -> Result<u16, PortError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(PortError::Empty);
    }
    let n: u16 = s.parse().map_err(PortError::NotANumber)?;
    if n < 1024 {
        return Err(PortError::Reserved(n));
    }
    Ok(n)
}

// Only with `--features std`: std::io::Error exists only in std.
#[cfg(feature = "std")]
impl From<PortError> for std::io::Error {
    fn from(e: PortError) -> Self {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, e)
    }
}

#[cfg(test)]
mod tests {
    extern crate std; // the test harness links std anyway; this lets the tests name it
    use super::*;
    use std::string::ToString;

    #[test]
    fn accepts_high_ports() {
        assert_eq!(parse_port(" 8080 "), Ok(8080));
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(parse_port(""), Err(PortError::Empty));
        assert_eq!(parse_port("80"), Err(PortError::Reserved(80)));
        assert_eq!(
            parse_port("http").unwrap_err().to_string(),
            "port is not a number"
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn converts_to_io_error() {
        let e: std::io::Error = PortError::Reserved(80).into();
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput);
        assert_eq!(e.to_string(), "port 80 is reserved");
    }
}
