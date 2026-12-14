// Overview lesson 11: Error handling patterns (quiz)
// expect-error: E0277

#[derive(Debug)]
struct ConfigError(std::io::Error);

#[derive(Debug)]
struct AppError(ConfigError);

impl From<std::io::Error> for ConfigError { fn from(e: std::io::Error) -> Self { ConfigError(e) } }
impl From<ConfigError> for AppError { fn from(e: ConfigError) -> Self { AppError(e) } }

fn load() -> Result<String, AppError> {
    Ok(std::fs::read_to_string("app.toml")?)
}

fn main() {
    println!("{}", load().is_ok());
}
