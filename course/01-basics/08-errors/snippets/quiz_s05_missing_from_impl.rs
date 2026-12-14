// Lesson section 5 quiz: without From<ParseIntError>, ? can't convert the error
// expect-error: E0277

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

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self { AppError::Io(e) }
}
// impl From<ParseIntError> for AppError { ... }   (deleted)

fn read_count(path: &str) -> Result<i64, AppError> {
    let text = std::fs::read_to_string(path)?;
    let n = text.trim().parse::<i64>()?;   // error[E0277]: `?` couldn't convert the error to `AppError`
    Ok(n)
}

fn main() {
    let _ = read_count("count.txt");
}
