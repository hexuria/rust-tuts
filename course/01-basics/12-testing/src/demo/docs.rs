//! Sections 6 and 7: doc comments, intra-doc links and doctests.
//!
//! The main type is [`Celsius`]; [`parse_celsius`] reads one from text and
//! [`read_celsius`] from a file. Prices live in a different module:
//! [`crate::demo::money::parse_price`].
//!
//! A block marked `ignore` is not even compiled. Prefer `no_run` or `text`;
//! use `ignore` only for code that cannot compile, like this sketch:
//!
//! ```ignore
//! // `thermostat` is not a real crate, so this would not compile.
//! let t = thermostat::current()?;
//! ```
//!
//! A block marked `text` is not Rust at all, for example program output:
//!
//! ```text
//! 21.5°C
//! ```

use std::error::Error;
use std::fmt;
use std::num::ParseFloatError;
use std::path::Path;

/// The lowest possible temperature, in degrees Celsius.
pub const ABSOLUTE_ZERO: f64 = -273.15;

/// A temperature in degrees Celsius.
///
/// Make one with [`Celsius::new`] or [`parse_celsius`], and convert it with
/// [`to_fahrenheit`](Celsius::to_fahrenheit). The field is private, so every
/// value has passed the check in `new`:
///
/// ```compile_fail
/// use basics_12_testing::demo::docs::Celsius;
///
/// let t = Celsius(-500.0); // error[E0603]: the constructor is private
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celsius(f64);

impl Celsius {
    /// Creates a temperature.
    ///
    /// # Panics
    ///
    /// Panics if `degrees` is below [`ABSOLUTE_ZERO`].
    ///
    /// ```should_panic
    /// use basics_12_testing::demo::docs::Celsius;
    ///
    /// let _ = Celsius::new(-300.0); // below absolute zero: panics
    /// ```
    pub fn new(degrees: f64) -> Celsius {
        assert!(degrees >= ABSOLUTE_ZERO, "{degrees} is below absolute zero");
        Celsius(degrees)
    }

    /// The temperature in degrees Celsius.
    pub fn degrees(self) -> f64 {
        self.0
    }

    /// Converts to degrees Fahrenheit.
    ///
    /// # Examples
    ///
    /// ```
    /// use basics_12_testing::demo::docs::Celsius;
    ///
    /// let boiling = Celsius::new(100.0);
    /// assert_eq!(boiling.to_fahrenheit(), 212.0);
    /// ```
    pub fn to_fahrenheit(self) -> f64 {
        self.0 * 9.0 / 5.0 + 32.0
    }
}

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}

/// Parses a temperature such as `"21.5C"` or `"-4 C"`.
///
/// The `C` is optional and whitespace around the number is ignored.
///
/// # Errors
///
/// Returns a [`ParseFloatError`] if the rest is not a number.
///
/// # Panics
///
/// Panics if the number is below [`ABSOLUTE_ZERO`], like [`Celsius::new`].
///
/// # Examples
///
/// ```
/// # use basics_12_testing::demo::docs::parse_celsius;
/// # fn main() -> Result<(), std::num::ParseFloatError> {
/// let t = parse_celsius("21.5C")?;
/// assert_eq!(t.to_string(), "21.5°C");
/// # Ok(())
/// # }
/// ```
///
/// The short form: end the block with `Ok::<(), E>(())` and rustdoc writes
/// the `main` that returns `Result` for you.
///
/// ```
/// use basics_12_testing::demo::docs::parse_celsius;
///
/// let t = parse_celsius("-4 C")?;
/// assert_eq!(t.degrees(), -4.0);
/// assert!(parse_celsius("warm").is_err());
/// Ok::<(), std::num::ParseFloatError>(())
/// ```
pub fn parse_celsius(s: &str) -> Result<Celsius, ParseFloatError> {
    let number = s.trim().strip_suffix('C').unwrap_or(s).trim();
    Ok(Celsius::new(number.parse()?))
}

/// Reads a temperature from a file that holds one line like `21.5C`.
///
/// # Errors
///
/// Fails if the file cannot be read or does not hold a number.
///
/// ```no_run
/// use basics_12_testing::demo::docs::read_celsius;
///
/// // Compiled but never run: the file does not exist where tests run.
/// let t = read_celsius("/etc/thermostat/setpoint.txt")?;
/// println!("set to {t}");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn read_celsius(path: impl AsRef<Path>) -> Result<Celsius, Box<dyn Error>> {
    let text = std::fs::read_to_string(path)?;
    Ok(parse_celsius(&text)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freezing_point() {
        assert_eq!(Celsius::new(0.0).to_fahrenheit(), 32.0);
    }

    #[test]
    fn missing_file_is_an_error() {
        assert!(read_celsius("/no/such/file.txt").is_err());
    }
}
