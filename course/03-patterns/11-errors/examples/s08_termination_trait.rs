// Lesson section 08: Errors at boundaries: exit codes, HTTP, messages
// expect: exit-code 65

use std::fmt;
use std::process::{ExitCode, Termination};

#[derive(Debug)]
enum CliError {
    BadData { line: usize, msg: String },
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::BadData { line, msg } => write!(f, "line {line}: {msg}"),
        }
    }
}

/// What main returns: the runtime calls `report` on it.
struct Outcome(Result<(), CliError>);

impl Termination for Outcome {
    fn report(self) -> ExitCode {
        match self.0 {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}"); // Display, not Debug
                match e {
                    CliError::BadData { .. } => ExitCode::from(65),
                }
            }
        }
    }
}

fn run() -> Result<(), CliError> {
    let lines = ["10", "20", "thirty"];
    for (i, l) in lines.iter().enumerate() {
        l.parse::<u32>().map_err(|e| CliError::BadData { line: i + 1, msg: e.to_string() })?;
    }
    Ok(())
}

fn main() -> Outcome {
    Outcome(run())
}
