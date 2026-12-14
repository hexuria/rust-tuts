// Lesson section 04: Source chains and error reports

use std::error::Error;
use std::fmt;
use std::io;

// Three layers. Each Display describes only its own layer.
#[derive(Debug)]
struct LoadError {
    path: String,
    source: io::Error,
}

#[derive(Debug)]
struct StartError {
    source: LoadError,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "loading `{}`", self.path)
    }
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("starting server")
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

impl Error for StartError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

/// Every error in the chain, outermost first.
fn chain<'a>(e: &'a (dyn Error + 'static)) -> impl Iterator<Item = &'a (dyn Error + 'static)> {
    std::iter::successors(Some(e), |&e| e.source())
}

/// Formats a whole chain: one line with `{}`, several lines with `{:#}`.
struct Report<'a>(&'a (dyn Error + 'static));

impl fmt::Display for Report<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            write!(f, "{}", self.0)?;
            for (i, cause) in chain(self.0).skip(1).enumerate() {
                if i == 0 {
                    write!(f, "\n\nCaused by:")?;
                }
                write!(f, "\n    {i}: {cause}")?;
            }
            Ok(())
        } else {
            let parts: Vec<String> = chain(self.0).map(|e| e.to_string()).collect();
            f.write_str(&parts.join(": "))
        }
    }
}

fn main() {
    let err = StartError {
        source: LoadError {
            path: "app.toml".into(),
            source: io::Error::from(io::ErrorKind::NotFound),
        },
    };
    println!("{err}");
    println!("{}", Report(&err));
    println!("{:#}", Report(&err));
    let root = chain(&err).last().unwrap();
    println!("root cause: {root}");
}

// expect-stdout:
// starting server
// starting server: loading `app.toml`: entity not found
// starting server
//
// Caused by:
//     0: loading `app.toml`
//     1: entity not found
// root cause: entity not found
