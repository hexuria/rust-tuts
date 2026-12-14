// Overview lesson 11: Error handling patterns
// expect: exit-code 65

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;
use std::process::ExitCode;

#[derive(Debug)]
struct ConfigError { key: &'static str, source: ParseIntError }

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad value for `{}`", self.key) // this layer only
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> { Some(&self.source) }
}

fn port(raw: &str) -> Result<u16, ConfigError> {
    raw.parse().map_err(|source| ConfigError { key: "port", source })
}

fn main() -> ExitCode {
    match port("80x") {
        Ok(p) => { println!("port {p}"); ExitCode::SUCCESS }
        Err(e) => {
            let mut msg = e.to_string();
            let mut cur = e.source();
            while let Some(cause) = cur {
                msg += &format!(": {cause}");
                cur = cause.source();
            }
            println!("error: {msg}"); // a real CLI would use eprintln!
            ExitCode::from(65) // EX_DATAERR
        }
    }
}

// expect-stdout:
// error: bad value for `port`: invalid digit found in string
