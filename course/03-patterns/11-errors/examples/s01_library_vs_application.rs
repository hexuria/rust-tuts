// Lesson section 01: Library errors vs application errors

use std::error::Error;
use std::fmt;

// ---- library side: a typed error that callers can match on ----

#[derive(Debug, PartialEq)]
pub enum ParseDurationError {
    Empty,
    BadNumber(String),
    UnknownUnit(char),
}

impl fmt::Display for ParseDurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseDurationError::Empty => f.write_str("empty duration"),
            ParseDurationError::BadNumber(s) => write!(f, "`{s}` is not a number"),
            ParseDurationError::UnknownUnit(c) => {
                write!(f, "unknown unit `{c}` (expected s, m or h)")
            }
        }
    }
}

impl Error for ParseDurationError {}

/// "90s", "2m" or "1h" as seconds.
pub fn parse_secs(s: &str) -> Result<u64, ParseDurationError> {
    let s = s.trim();
    let unit = s.chars().last().ok_or(ParseDurationError::Empty)?;
    let digits = &s[..s.len() - unit.len_utf8()];
    let n: u64 = digits
        .parse()
        .map_err(|_| ParseDurationError::BadNumber(digits.to_string()))?;
    match unit {
        's' => Ok(n),
        'm' => Ok(n * 60),
        'h' => Ok(n * 3600),
        other => Err(ParseDurationError::UnknownUnit(other)),
    }
}

// ---- application side: one catch-all type, messages for a human ----

fn timeout_from(arg: &str) -> Result<u64, Box<dyn Error>> {
    let secs = match parse_secs(arg) {
        // The library error is a value we can inspect, so the app can
        // recover from one specific case: a bare number means seconds.
        Err(ParseDurationError::UnknownUnit(_)) if arg.trim().parse::<u64>().is_ok() => {
            arg.trim().parse()?
        }
        other => other?,
    };
    if secs > 3600 {
        return Err(format!("timeout {secs}s is longer than an hour").into());
    }
    Ok(secs)
}

fn main() {
    for arg in ["90s", "2m", "30", "5x", "abcs", "2h", ""] {
        match timeout_from(arg) {
            Ok(secs) => println!("{arg:>4} -> {secs}s"),
            Err(e) => println!("{arg:>4} -> error: {e}"),
        }
    }
}

// expect-stdout:
//  90s -> 90s
//   2m -> 120s
//   30 -> 30s
//   5x -> error: unknown unit `x` (expected s, m or h)
// abcs -> error: `abc` is not a number
//   2h -> error: timeout 7200s is longer than an hour
//      -> error: empty duration
