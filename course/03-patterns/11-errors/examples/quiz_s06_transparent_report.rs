// Lesson section 06: What thiserror generates, written by hand (quiz)

use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
struct ConfigError {
    path: String,
    source: io::Error,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot load `{}`", self.path)
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

#[derive(Debug)]
enum AppError {
    // #[error(transparent)]
    Config(ConfigError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Config(e) => fmt::Display::fmt(e, f),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Config(e) => e.source(),
        }
    }
}

fn report(e: &(dyn Error + 'static)) -> String {
    let parts: Vec<String> =
        std::iter::successors(Some(e), |&e| e.source()).map(|e| e.to_string()).collect();
    parts.join(": ")
}

fn main() {
    let e = AppError::Config(ConfigError {
        path: "app.toml".into(),
        source: io::Error::from(io::ErrorKind::PermissionDenied),
    });
    println!("{}", report(&e));
}

// expect-stdout:
// cannot load `app.toml`: permission denied
