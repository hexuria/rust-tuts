// Lesson section 04: Extension traits on Result and Option: adding context (quiz)
// expect-error: E0277

use std::num::ParseIntError;

#[derive(Debug)]
struct AppError(String);

impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError(e.to_string())
    }
}

fn load(path: &str) -> Result<u16, AppError> {
    let text = std::fs::read_to_string(path)?;
    Ok(text.trim().parse()?)
}

fn main() {
    let _ = load("port.txt");
}
