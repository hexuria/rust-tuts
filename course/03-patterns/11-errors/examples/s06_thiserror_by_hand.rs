// Lesson section 06: What thiserror generates, written by hand

use std::error::Error;
use std::fmt;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
pub struct StatusError {
    pub code: u16,
}

impl fmt::Display for StatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "server answered {}", self.code)
    }
}

impl Error for StatusError {}

#[derive(Debug)]
pub enum FetchError {
    // #[error("invalid url `{url}`")]
    InvalidUrl { url: String },
    // #[error("timed out after {0} ms")]
    Timeout(u64),
    // #[error("cannot read the response body")]
    Body(/* #[from] */ io::Error),
    // #[error("request rejected")]
    Rejected { /* #[source] */ cause: StatusError },
    // #[error(transparent)]
    BadLength(/* #[from] */ ParseIntError),
}

// #[error(...)] on each variant becomes one arm of Display.
impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FetchError::InvalidUrl { url } => write!(f, "invalid url `{url}`"),
            FetchError::Timeout(ms) => write!(f, "timed out after {ms} ms"),
            FetchError::Body(_) => f.write_str("cannot read the response body"),
            FetchError::Rejected { .. } => f.write_str("request rejected"),
            FetchError::BadLength(e) => fmt::Display::fmt(e, f), // transparent
        }
    }
}

// #[from] and #[source] become arms of source(); transparent forwards.
impl Error for FetchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            FetchError::InvalidUrl { .. } | FetchError::Timeout(_) => None,
            FetchError::Body(e) => Some(e),
            FetchError::Rejected { cause } => Some(cause),
            FetchError::BadLength(e) => e.source(), // transparent: skip a layer
        }
    }
}

// Each #[from] becomes a From impl, so `?` converts.
impl From<io::Error> for FetchError {
    fn from(e: io::Error) -> Self {
        FetchError::Body(e)
    }
}

impl From<ParseIntError> for FetchError {
    fn from(e: ParseIntError) -> Self {
        FetchError::BadLength(e)
    }
}

fn report(e: &(dyn Error + 'static)) -> String {
    let parts: Vec<String> =
        std::iter::successors(Some(e), |&e| e.source()).map(|e| e.to_string()).collect();
    parts.join(": ")
}

fn main() {
    let errors = [
        FetchError::InvalidUrl { url: "htp:/x".into() },
        FetchError::Timeout(3000),
        io::Error::from(io::ErrorKind::UnexpectedEof).into(),
        FetchError::Rejected { cause: StatusError { code: 503 } },
        "12x".parse::<u64>().unwrap_err().into(),
    ];
    for e in &errors {
        println!("{}", report(e));
    }
}

// expect-stdout:
// invalid url `htp:/x`
// timed out after 3000 ms
// cannot read the response body: unexpected end of file
// request rejected: server answered 503
// invalid digit found in string
