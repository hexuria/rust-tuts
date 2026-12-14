// Lesson section 03: Opaque error types

mod config {
    use std::error::Error as StdError;
    use std::fmt;

    /// What went wrong, in a form callers can match on.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum ErrorKind {
        MissingKey,
        BadValue,
    }

    /// The public error type: one pointer wide, every field private.
    #[derive(Debug)]
    pub struct Error {
        inner: Box<Inner>,
    }

    #[derive(Debug)]
    struct Inner {
        kind: ErrorKind,
        key: String,
        source: Option<Box<dyn StdError + Send + Sync>>,
    }

    impl Error {
        // Constructors are private: only this module creates errors.
        fn new(kind: ErrorKind, key: &str, source: Option<Box<dyn StdError + Send + Sync>>) -> Self {
            Error { inner: Box::new(Inner { kind, key: key.to_string(), source }) }
        }

        pub fn kind(&self) -> ErrorKind {
            self.inner.kind
        }

        pub fn key(&self) -> &str {
            &self.inner.key
        }
    }

    impl fmt::Display for Error {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self.inner.kind {
                ErrorKind::MissingKey => write!(f, "missing key `{}`", self.inner.key),
                ErrorKind::BadValue => write!(f, "bad value for `{}`", self.inner.key),
            }
        }
    }

    impl StdError for Error {
        fn source(&self) -> Option<&(dyn StdError + 'static)> {
            self.inner.source.as_deref().map(|e| e as &(dyn StdError + 'static))
        }
    }

    /// Finds `key = value` in `text` and parses the value.
    pub fn get_u16(text: &str, key: &str) -> Result<u16, Error> {
        let value = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .find(|(k, _)| k.trim() == key)
            .map(|(_, v)| v.trim())
            .ok_or_else(|| Error::new(ErrorKind::MissingKey, key, None))?;
        value
            .parse()
            .map_err(|e| Error::new(ErrorKind::BadValue, key, Some(Box::new(e))))
    }
}

use std::error::Error as _;

fn main() {
    let text = "port = 8080\nworkers = lots\n";
    for key in ["port", "workers", "timeout"] {
        match config::get_u16(text, key) {
            Ok(v) => println!("{key} = {v}"),
            Err(e) => {
                // In another crate this match also needs a `_` arm,
                // because ErrorKind is #[non_exhaustive].
                let action = match e.kind() {
                    config::ErrorKind::MissingKey => "using the default",
                    config::ErrorKind::BadValue => "giving up",
                };
                println!("{e} (key {}): {action}", e.key());
                if let Some(cause) = e.source() {
                    println!("  caused by: {cause}");
                }
            }
        }
    }
    println!("size_of::<config::Error>() = {}", std::mem::size_of::<config::Error>());
    println!("size_of::<Result<(), config::Error>>() = {}", std::mem::size_of::<Result<(), config::Error>>());
}

// expect-stdout:
// port = 8080
// bad value for `workers` (key workers): giving up
//   caused by: invalid digit found in string
// missing key `timeout` (key timeout): using the default
// size_of::<config::Error>() = 8
// size_of::<Result<(), config::Error>>() = 8
