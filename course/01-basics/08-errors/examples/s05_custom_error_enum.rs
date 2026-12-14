// Lesson section 5: a custom error enum with Display, Error and From
// main writes two small files to the temp directory to show the three outcomes.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum AppError {
    Io(std::io::Error),
    Parse(ParseIntError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "I/O error: {e}"),
            AppError::Parse(e) => write!(f, "parse error: {e}"),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Io(e) => Some(e),
            AppError::Parse(e) => Some(e),
        }
    }
}

// These two impls are what let ? convert the error types:
impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self { AppError::Io(e) }
}
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self { AppError::Parse(e) }
}

fn read_count(path: &str) -> Result<i64, AppError> {
    let text = std::fs::read_to_string(path)?;   // io::Error  -> AppError::Io
    let n = text.trim().parse::<i64>()?;         // ParseIntError -> AppError::Parse
    Ok(n)
}

fn main() {
    let dir = std::env::temp_dir().join(format!("rust-tuts-errors-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let good = dir.join("good.txt");
    let bad = dir.join("bad.txt");
    std::fs::write(&good, "41\n").unwrap();
    std::fs::write(&bad, "forty\n").unwrap();

    println!("{:?}", read_count(good.to_str().unwrap()));        // Ok(41)
    match read_count(dir.join("missing.txt").to_str().unwrap()) {
        Err(e) => println!("{e}"),        // I/O error: No such file or directory (os error 2)
        Ok(n) => println!("unexpected {n}"),
    }
    match read_count(bad.to_str().unwrap()) {
        Err(e) => {
            println!("{e}");              // parse error: invalid digit found in string
            println!("source: {}", e.source().unwrap()); // source: invalid digit found in string
        }
        Ok(n) => println!("unexpected {n}"),
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

// expect-stdout:
// Ok(41)
// I/O error: No such file or directory (os error 2)
// parse error: invalid digit found in string
// source: invalid digit found in string
