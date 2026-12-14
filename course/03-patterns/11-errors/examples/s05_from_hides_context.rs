// Lesson section 05: Layering errors across modules

use std::error::Error;
use std::fmt;
use std::io;

// Pretend file system: only "app.toml" exists.
fn read(path: &str) -> io::Result<String> {
    match path {
        "app.toml" => Ok("data = rows.csv".into()),
        _ => Err(io::Error::from(io::ErrorKind::NotFound)),
    }
}

// ---- Version 1: a From impl makes `?` easy and the message useless ----

#[derive(Debug)]
enum LoadError {
    Io(io::Error),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io(e) => write!(f, "I/O error: {e}"),
        }
    }
}

impl Error for LoadError {}

impl From<io::Error> for LoadError {
    fn from(e: io::Error) -> Self {
        LoadError::Io(e)
    }
}

fn load_v1(config: &str) -> Result<String, LoadError> {
    let cfg = read(config)?;
    let data_path = cfg.trim_start_matches("data = ");
    let rows = read(data_path)?; // same conversion, different meaning
    Ok(rows)
}

// ---- Version 2: no From; each call site says what it was doing ----

#[derive(Debug)]
enum LoadError2 {
    ReadConfig { path: String, source: io::Error },
    ReadData { path: String, source: io::Error },
}

impl fmt::Display for LoadError2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError2::ReadConfig { path, .. } => write!(f, "reading config `{path}`"),
            LoadError2::ReadData { path, .. } => write!(f, "reading data file `{path}`"),
        }
    }
}

impl Error for LoadError2 {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LoadError2::ReadConfig { source, .. } | LoadError2::ReadData { source, .. } => {
                Some(source)
            }
        }
    }
}

fn load_v2(config: &str) -> Result<String, LoadError2> {
    let cfg = read(config)
        .map_err(|source| LoadError2::ReadConfig { path: config.into(), source })?;
    let data_path = cfg.trim_start_matches("data = ");
    let rows = read(data_path)
        .map_err(|source| LoadError2::ReadData { path: data_path.into(), source })?;
    Ok(rows)
}

fn main() {
    for config in ["missing.toml", "app.toml"] {
        println!("v1 {config}: {}", load_v1(config).unwrap_err());
        let e = load_v2(config).unwrap_err();
        println!("v2 {config}: {e}: {}", e.source().unwrap());
    }
}

// expect-stdout:
// v1 missing.toml: I/O error: entity not found
// v2 missing.toml: reading config `missing.toml`: entity not found
// v1 app.toml: I/O error: entity not found
// v2 app.toml: reading data file `rows.csv`: entity not found
