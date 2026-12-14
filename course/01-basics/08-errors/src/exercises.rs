//! Exercises for lesson 8, Option, Result and error handling.
//!
//! Replace each `todo!()` and run `cargo test -p basics-08-errors`.
//! The reference solutions are in `src/solutions.rs`.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// Exercise 1 (warm-up): middle name with `?` on `Option`.
///
/// Return the middle word only when `full` has exactly three
/// whitespace-separated words. `"John Ronald Tolkien"` gives `Some("Ronald")`;
/// `"Ada Lovelace"` and `"a b c d"` give `None`.
pub fn middle_name(full: &str) -> Option<&str> {
    let _ = full;
    todo!("exercise 1")
}

/// Exercise 2 (easy-medium): parse a `key=value` line.
///
/// Whitespace around the key and the value is ignored:
/// `" retries = 3 "` gives `Ok(("retries".to_string(), 3))`.
/// A line without `=`, an empty key, or a value that is not an `i32` returns
/// a descriptive `Err` message. For a bad value the message names the key.
pub fn parse_kv(line: &str) -> Result<(String, i32), String> {
    let _ = line;
    todo!("exercise 2")
}

/// Exercise 3 (medium): the error type for [`parse_rgb`].
///
/// The variants are given. Write the `Display`, `Error` (with `source`) and
/// `From<ParseIntError>` impls below.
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
    /// A short lowercase message, e.g. "expected 6 hex digits, got 3".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = f;
        todo!("exercise 3")
    }
}

impl Error for ColorError {
    /// `BadHex` exposes its `ParseIntError`; the other variants have no source.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        todo!("exercise 3")
    }
}

impl From<ParseIntError> for ColorError {
    /// Wrap the error in `BadHex`, so `?` works on `u8::from_str_radix`.
    fn from(e: ParseIntError) -> Self {
        let _ = e;
        todo!("exercise 3")
    }
}

/// Exercise 3 (medium): parse `"#ff8000"` into `(255, 128, 0)`.
///
/// Use plain `?` on `u8::from_str_radix`. `"#fff"` is `WrongLength(3)`,
/// `"ff8000"` is `MissingHash`, `"#gg0000"` is `BadHex(..)`.
pub fn parse_rgb(s: &str) -> Result<(u8, u8, u8), ColorError> {
    let _ = s;
    todo!("exercise 3")
}

/// Exercise 4 (harder): sum the numbers in a text, one per line.
///
/// Skip blank (or whitespace-only) lines and trim the others. Fail on the
/// first bad line with a message like `line 2: invalid digit found in string`,
/// counting lines from 1 including the blank ones. Use a single iterator chain
/// that collects into a `Result`.
pub fn sum_lines(text: &str) -> Result<i64, Box<dyn Error>> {
    let _ = text;
    todo!("exercise 4")
}
