// Lesson section 6 quiz: returning Err from main prints the Debug form
// This program is meant to fail: it prints `Error: Missing("port")` to stderr
// and exits with status 1 (not 101: it is not a panic). The checker only builds it.
// expect: exit-code 1

use std::error::Error;
use std::fmt;

#[derive(Debug)]
#[allow(dead_code)]
enum ConfigError {
    Missing(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Missing(key) => write!(f, "missing key `{key}`"),
        }
    }
}

impl Error for ConfigError {}

fn main() -> Result<(), Box<dyn Error>> {
    Err(ConfigError::Missing("port".into()))?;
    Ok(())
}
