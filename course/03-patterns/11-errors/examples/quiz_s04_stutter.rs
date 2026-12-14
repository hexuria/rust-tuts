// Lesson section 04: Source chains and error reports (quiz)

use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
struct LoadError {
    path: String,
    source: io::Error,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "loading `{}`: {}", self.path, self.source)
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

fn report(e: &(dyn Error + 'static)) -> String {
    let parts: Vec<String> =
        std::iter::successors(Some(e), |&e| e.source()).map(|e| e.to_string()).collect();
    parts.join(": ")
}

fn main() {
    let err = LoadError { path: "app.toml".into(), source: io::ErrorKind::NotFound.into() };
    println!("{}", report(&err));
}

// expect-stdout:
// loading `app.toml`: entity not found: entity not found
