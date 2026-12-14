// Lesson section 07: Box<dyn Error + Send + Sync> and downcasting

use std::error::Error as StdError;
use std::fmt;
use std::io;

type BoxError = Box<dyn StdError + Send + Sync + 'static>;

/// A tiny anyhow::Error: any error, plus context layers.
pub struct AnyError(BoxError);

pub type Result<T, E = AnyError> = std::result::Result<T, E>;

// A plain message (what anyhow!("...") creates).
#[derive(Debug)]
struct Message(String);

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl StdError for Message {}

// A context layer (what .context("...") creates).
#[derive(Debug)]
struct ContextError {
    msg: String,
    source: BoxError,
}

impl fmt::Display for ContextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.msg)
    }
}

impl StdError for ContextError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(self.source.as_ref())
    }
}

impl AnyError {
    pub fn msg(m: impl fmt::Display) -> Self {
        AnyError(Box::new(Message(m.to_string())))
    }

    pub fn context(self, msg: impl fmt::Display) -> Self {
        AnyError(Box::new(ContextError { msg: msg.to_string(), source: self.0 }))
    }

    pub fn chain(&self) -> impl Iterator<Item = &(dyn StdError + 'static)> {
        let top: &(dyn StdError + 'static) = self.0.as_ref();
        std::iter::successors(Some(top), |&e| e.source())
    }

    /// Like anyhow's downcast_ref: looks through every layer.
    pub fn downcast_ref<T: StdError + 'static>(&self) -> Option<&T> {
        self.chain().find_map(|e| e.downcast_ref::<T>())
    }
}

// Any real error converts with `?`. This blanket impl only compiles
// because AnyError does NOT implement std::error::Error itself.
impl<E: StdError + Send + Sync + 'static> From<E> for AnyError {
    fn from(e: E) -> Self {
        AnyError(Box::new(e))
    }
}

impl fmt::Display for AnyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

// Debug prints the whole chain, so `fn main() -> Result<()>` reads well.
impl fmt::Debug for AnyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)?;
        for (i, cause) in self.chain().skip(1).enumerate() {
            if i == 0 {
                write!(f, "\n\nCaused by:")?;
            }
            write!(f, "\n    {i}: {cause}")?;
        }
        Ok(())
    }
}

/// `.context(..)` on any Result whose error converts into AnyError.
pub trait Context<T> {
    fn context(self, msg: impl fmt::Display) -> Result<T>;
}

impl<T, E: Into<AnyError>> Context<T> for std::result::Result<T, E> {
    fn context(self, msg: impl fmt::Display) -> Result<T> {
        self.map_err(|e| e.into().context(msg))
    }
}

macro_rules! anyhow {
    ($($arg:tt)*) => { AnyError::msg(format!($($arg)*)) };
}

macro_rules! bail {
    ($($arg:tt)*) => { return Err(anyhow!($($arg)*)) };
}

// ---- application code ----

fn read(path: &str) -> io::Result<String> {
    match path {
        "app.toml" => Ok("workers = 0".into()),
        _ => Err(io::ErrorKind::NotFound.into()),
    }
}

fn workers(path: &str) -> Result<u32> {
    let text = read(path).context(format!("reading {path}"))?;
    let raw = text.strip_prefix("workers = ").ok_or_else(|| anyhow!("no `workers` in {path}"))?;
    let n: u32 = raw.parse().context("parsing workers")?;
    if n == 0 {
        bail!("workers must be at least 1, got {n}");
    }
    Ok(n)
}

fn main() {
    for path in ["app.toml", "other.toml"] {
        let err = workers(path).context("starting the pool").unwrap_err();
        println!("{err}");
        println!("{err:?}");
        if let Some(io) = err.downcast_ref::<io::Error>() {
            println!("(found an io::Error of kind {:?})", io.kind());
        }
        println!("---");
    }
}

// expect-stdout:
// starting the pool
// starting the pool
//
// Caused by:
//     0: workers must be at least 1, got 0
// ---
// starting the pool
// starting the pool
//
// Caused by:
//     0: reading other.toml
//     1: entity not found
// (found an io::Error of kind NotFound)
// ---
