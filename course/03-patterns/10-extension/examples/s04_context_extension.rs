// Lesson section 04: Extension traits on Result and Option: adding context

use std::collections::HashMap;
use std::error::Error as StdError;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
pub struct AppError {
    msg: String,
    source: Option<Box<dyn StdError + Send + Sync + 'static>>,
}

impl AppError {
    pub fn msg(msg: impl Into<String>) -> Self {
        AppError { msg: msg.into(), source: None }
    }

    /// The whole chain on one line: "outer: inner: root".
    pub fn report(&self) -> String {
        let mut out = self.msg.clone();
        let mut cur = StdError::source(self);
        while let Some(e) = cur {
            out.push_str(": ");
            out.push_str(&e.to_string());
            cur = e.source();
        }
        out
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.msg) // only this layer; source() exposes the rest
    }
}

impl StdError for AppError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source.as_deref().map(|e| e as &(dyn StdError + 'static))
    }
}

// Plain `?` on a ParseIntError still works, with a generic message.
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError { msg: "invalid number".into(), source: Some(Box::new(e)) }
    }
}

pub trait Context<T> {
    fn context(self, msg: &str) -> Result<T, AppError>;
    fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, AppError>;
}

impl<T, E> Context<T> for Result<T, E>
where
    E: StdError + Send + Sync + 'static,
{
    fn context(self, msg: &str) -> Result<T, AppError> {
        self.map_err(|e| AppError { msg: msg.to_string(), source: Some(Box::new(e)) })
    }
    fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, AppError> {
        self.map_err(|e| AppError { msg: f(), source: Some(Box::new(e)) })
    }
}

impl<T> Context<T> for Option<T> {
    fn context(self, msg: &str) -> Result<T, AppError> {
        self.ok_or_else(|| AppError::msg(msg))
    }
    fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, AppError> {
        self.ok_or_else(|| AppError::msg(f()))
    }
}

fn parse_port(raw: &str) -> Result<u16, AppError> {
    let port: u16 = raw.trim().parse()?; // uses From<ParseIntError>
    if port == 0 {
        return Err(AppError::msg("port 0 is reserved"));
    }
    Ok(port)
}

fn port_from(env: &HashMap<&str, &str>, key: &str) -> Result<u16, AppError> {
    let raw = env.get(key).with_context(|| format!("{key} is not set"))?;
    parse_port(raw).with_context(|| format!("reading {key}"))
}

fn main() {
    let env = HashMap::from([("PORT", "80x"), ("ADMIN_PORT", "9000"), ("ZERO", "0")]);
    for key in ["ADMIN_PORT", "PORT", "DEBUG_PORT", "ZERO"] {
        match port_from(&env, key) {
            Ok(p) => println!("{key} = {p}"),
            Err(e) => println!("{}", e.report()),
        }
    }
}

// expect-stdout:
// ADMIN_PORT = 9000
// reading PORT: invalid number: invalid digit found in string
// DEBUG_PORT is not set
// reading ZERO: port 0 is reserved
