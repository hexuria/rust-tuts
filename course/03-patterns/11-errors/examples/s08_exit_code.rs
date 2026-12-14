// Lesson section 08: Errors at boundaries: exit codes, HTTP, messages
// expect: exit-code 66

use std::fmt;
use std::process::ExitCode;

#[derive(Debug)]
enum CliError {
    Usage(String),
    NoInput(String),
    BadData { line: usize },
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Usage(msg) => write!(f, "{msg}\nusage: wc-lite <file>"),
            CliError::NoInput(path) => write!(f, "cannot open `{path}`"),
            CliError::BadData { line } => write!(f, "line {line} is not valid UTF-8"),
        }
    }
}

impl CliError {
    /// Codes from BSD's sysexits.h, a common convention for CLI tools.
    fn exit_code(&self) -> ExitCode {
        match self {
            CliError::Usage(_) => ExitCode::from(64),     // EX_USAGE
            CliError::BadData { .. } => ExitCode::from(65), // EX_DATAERR
            CliError::NoInput(_) => ExitCode::from(66),   // EX_NOINPUT
        }
    }
}

fn run(args: &[&str]) -> Result<usize, CliError> {
    let [path] = args else {
        return Err(CliError::Usage(format!("expected 1 argument, got {}", args.len())));
    };
    match *path {
        "notes.txt" => Ok(42),
        "photo.jpg" => Err(CliError::BadData { line: 1 }),
        _ => Err(CliError::NoInput(path.to_string())),
    }
}

fn main() -> ExitCode {
    // A real tool would use std::env::args(); fixed here so the run is repeatable.
    match run(&["missing.txt"]) {
        Ok(lines) => {
            println!("{lines} lines");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("wc-lite: {e}");
            e.exit_code()
        }
    }
}
