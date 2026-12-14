// Lesson section 05: Layering errors across modules (quiz)
// expect-error: E0277

use std::io;

#[derive(Debug)]
struct ConfigError(io::Error);

#[derive(Debug)]
struct AppError(ConfigError);

impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self {
        ConfigError(e)
    }
}

impl From<ConfigError> for AppError {
    fn from(e: ConfigError) -> Self {
        AppError(e)
    }
}

fn load() -> Result<String, AppError> {
    let text = std::fs::read_to_string("app.toml")?;
    Ok(text)
}

fn main() {
    println!("{:?}", load().is_ok());
}
