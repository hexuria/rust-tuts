// Lesson section 02: Designing error enums

use std::error::Error;
use std::fmt;

/// Everything that can go wrong in `Store::open`, and nothing else.
#[derive(Debug)]
#[non_exhaustive]
pub enum OpenError {
    NotFound { name: String },
    Locked { by_pid: u32 },
}

/// Everything that can go wrong in `Store::get`.
#[derive(Debug)]
#[non_exhaustive]
pub enum GetError {
    NoSuchKey { key: String },
    Corrupt { offset: u64 },
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpenError::NotFound { name } => write!(f, "store `{name}` does not exist"),
            OpenError::Locked { by_pid } => write!(f, "store is locked by process {by_pid}"),
        }
    }
}

impl fmt::Display for GetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GetError::NoSuchKey { key } => write!(f, "no key `{key}`"),
            GetError::Corrupt { offset } => write!(f, "corrupt record at byte {offset}"),
        }
    }
}

impl Error for OpenError {}
impl Error for GetError {}

pub struct Store;

impl Store {
    pub fn open(name: &str) -> Result<Store, OpenError> {
        match name {
            "main" => Ok(Store),
            "busy" => Err(OpenError::Locked { by_pid: 4242 }),
            _ => Err(OpenError::NotFound { name: name.to_string() }),
        }
    }

    pub fn get(&self, key: &str) -> Result<u64, GetError> {
        match key {
            "hits" => Ok(17),
            "bad" => Err(GetError::Corrupt { offset: 512 }),
            _ => Err(GetError::NoSuchKey { key: key.to_string() }),
        }
    }
}


fn main() {
    for name in ["main", "busy", "logs"] {
        match Store::open(name) {
            Ok(_) => println!("opened {name}"),
            // The caller only handles the two ways `open` can fail.
            Err(OpenError::Locked { by_pid }) => println!("retry later, pid {by_pid} holds the lock"),
            Err(e) => println!("cannot open: {e}"),
        }
    }

    let s = Store::open("main").unwrap();
    for key in ["hits", "misses", "bad"] {
        match s.get(key) {
            Ok(v) => println!("{key} = {v}"),
            Err(GetError::NoSuchKey { .. }) => println!("{key} = 0 (default)"),
            Err(e) => println!("cannot read {key}: {e}"),
        }
    }
}

// expect-stdout:
// opened main
// retry later, pid 4242 holds the lock
// cannot open: store `logs` does not exist
// hits = 17
// misses = 0 (default)
// cannot read bad: corrupt record at byte 512
