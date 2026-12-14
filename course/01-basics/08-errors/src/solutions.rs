//! Reference solutions for lesson 8, Option, Result and error handling.
//!
//! Same API as `src/exercises.rs`. Run the tests against these with
//! `cargo test -p basics-08-errors --features solutions`.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// Exercise 1: middle name with `?` on `Option`.
pub fn middle_name(full: &str) -> Option<&str> {
    let mut words = full.split_whitespace();
    words.next()?; // first
    let middle = words.next()?;
    words.next()?; // last
    if words.next().is_some() {
        return None;
    }
    Some(middle)
}

/// Exercise 2: parse a `key=value` line.
pub fn parse_kv(line: &str) -> Result<(String, i32), String> {
    let (k, v) = line
        .split_once('=')
        .ok_or_else(|| format!("no `=` in {line:?}"))?;
    let key = k.trim();
    if key.is_empty() {
        return Err("empty key".to_string());
    }
    let value = v
        .trim()
        .parse::<i32>()
        .map_err(|e| format!("bad value for {key}: {e}"))?;
    Ok((key.to_string(), value))
}

/// Exercise 3: the error type for [`parse_rgb`].
#[derive(Debug)]
pub enum ColorError {
    /// The string does not start with `#`.
    MissingHash,
    /// The part after `#` is not 6 ASCII characters; holds its length in chars.
    WrongLength(usize),
    /// A pair of characters is not valid hex.
    BadHex(ParseIntError),
}

impl fmt::Display for ColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ColorError::MissingHash => write!(f, "colour must start with `#`"),
            ColorError::WrongLength(n) => write!(f, "expected 6 hex digits, got {n}"),
            // The cause is available through source(), so don't repeat it here.
            ColorError::BadHex(_) => write!(f, "invalid hex digit"),
        }
    }
}

impl Error for ColorError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ColorError::BadHex(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseIntError> for ColorError {
    fn from(e: ParseIntError) -> Self {
        ColorError::BadHex(e)
    }
}

/// Exercise 3: parse `"#ff8000"` into `(255, 128, 0)`.
///
/// The ASCII check matters: `&hex[0..2]` slices bytes, and would panic on a
/// multi-byte character that straddles the boundary.
pub fn parse_rgb(s: &str) -> Result<(u8, u8, u8), ColorError> {
    let hex = s.strip_prefix('#').ok_or(ColorError::MissingHash)?;
    if hex.len() != 6 || !hex.is_ascii() {
        return Err(ColorError::WrongLength(hex.chars().count()));
    }
    let r = u8::from_str_radix(&hex[0..2], 16)?;
    let g = u8::from_str_radix(&hex[2..4], 16)?;
    let b = u8::from_str_radix(&hex[4..6], 16)?;
    Ok((r, g, b))
}

/// Exercise 4: sum the numbers in a text, one per line.
///
/// `enumerate()` before `filter` keeps the original line numbers. The chain
/// collects into `Result<Vec<i64>, String>`, and `?` boxes the `String`.
pub fn sum_lines(text: &str) -> Result<i64, Box<dyn Error>> {
    let nums = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| {
            l.trim()
                .parse::<i64>()
                .map_err(|e| format!("line {}: {e}", i + 1))
        })
        .collect::<Result<Vec<i64>, String>>()?;
    Ok(nums.iter().sum())
}
