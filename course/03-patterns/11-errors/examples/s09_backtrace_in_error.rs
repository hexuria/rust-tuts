// Lesson section 09: Backtraces and the panic policy

use std::backtrace::{Backtrace, BacktraceStatus};
use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub struct ParseError {
    line: usize,
    backtrace: Backtrace, // captured where the error is created
}

impl ParseError {
    fn new(line: usize) -> Self {
        // Cheap no-op unless RUST_LIB_BACKTRACE or RUST_BACKTRACE enables it.
        ParseError { line, backtrace: Backtrace::capture() }
    }

    pub fn backtrace(&self) -> &Backtrace {
        &self.backtrace
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "syntax error on line {}", self.line)
    }
}

impl Error for ParseError {}

fn parse(text: &str) -> Result<usize, ParseError> {
    for (i, line) in text.lines().enumerate() {
        if !line.contains('=') {
            return Err(ParseError::new(i + 1));
        }
    }
    Ok(text.lines().count())
}

fn main() {
    let e = parse("a = 1\noops\n").unwrap_err();
    println!("error: {e}");
    match e.backtrace().status() {
        BacktraceStatus::Captured => println!("backtrace:\n{}", e.backtrace()),
        BacktraceStatus::Disabled => println!("(set RUST_BACKTRACE=1 to capture a backtrace)"),
        _ => println!("(backtraces are not supported on this platform)"),
    }
    // force_capture ignores the environment variables.
    println!("forced capture: {:?}", Backtrace::force_capture().status());
}
