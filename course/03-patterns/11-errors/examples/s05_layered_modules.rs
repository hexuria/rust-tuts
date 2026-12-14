// Lesson section 05: Layering errors across modules

use std::error::Error;
use std::fmt;

mod config {
    use std::fmt;

    #[derive(Debug)]
    pub enum ConfigError {
        Missing(&'static str),
        BadPort(std::num::ParseIntError),
    }

    impl fmt::Display for ConfigError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                ConfigError::Missing(key) => write!(f, "`{key}` is not set"),
                ConfigError::BadPort(_) => f.write_str("`port` is not a valid port number"),
            }
        }
    }

    impl std::error::Error for ConfigError {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            match self {
                ConfigError::Missing(_) => None,
                ConfigError::BadPort(e) => Some(e),
            }
        }
    }

    pub fn port(raw: Option<&str>) -> Result<u16, ConfigError> {
        let raw = raw.ok_or(ConfigError::Missing("port"))?;
        raw.parse().map_err(ConfigError::BadPort)
    }
}

mod db {
    use std::fmt;

    #[derive(Debug)]
    pub enum DbError {
        Refused { port: u16 },
    }

    impl fmt::Display for DbError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                DbError::Refused { port } => write!(f, "connection refused on port {port}"),
            }
        }
    }

    impl std::error::Error for DbError {}

    pub fn connect(port: u16) -> Result<(), DbError> {
        if port == 5432 { Ok(()) } else { Err(DbError::Refused { port }) }
    }
}

// The application layer: one variant per lower layer, plus From for `?`.
#[derive(Debug)]
enum AppError {
    Config(config::ConfigError),
    Db(db::DbError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Config(_) => f.write_str("invalid configuration"),
            AppError::Db(_) => f.write_str("database unavailable"),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Config(e) => Some(e),
            AppError::Db(e) => Some(e),
        }
    }
}

impl From<config::ConfigError> for AppError {
    fn from(e: config::ConfigError) -> Self {
        AppError::Config(e)
    }
}

impl From<db::DbError> for AppError {
    fn from(e: db::DbError) -> Self {
        AppError::Db(e)
    }
}

fn start(raw_port: Option<&str>) -> Result<u16, AppError> {
    let port = config::port(raw_port)?; // ConfigError -> AppError::Config
    db::connect(port)?; // DbError -> AppError::Db
    Ok(port)
}

fn report(e: &(dyn Error + 'static)) -> String {
    let parts: Vec<String> =
        std::iter::successors(Some(e), |&e| e.source()).map(|e| e.to_string()).collect();
    parts.join(": ")
}

fn main() {
    for raw in [Some("5432"), Some("80x"), None, Some("6543")] {
        match start(raw) {
            Ok(port) => println!("connected on {port}"),
            Err(e) => println!("{}", report(&e)),
        }
    }
}

// expect-stdout:
// connected on 5432
// invalid configuration: `port` is not a valid port number: invalid digit found in string
// invalid configuration: `port` is not set
// database unavailable: connection refused on port 6543
