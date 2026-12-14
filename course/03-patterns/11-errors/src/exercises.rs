//! Exercises for the error handling patterns lesson. Replace every `todo!()`.
//!
//! Check your work with `cargo test -p patterns-11-errors`.
//! Reference solutions: `src/solutions.rs` (`cargo test -p patterns-11-errors --features solutions`).

// The stubs leave parameters, helpers and fields unused until you fill them in.
#![allow(unused_variables, dead_code, unused_imports)]

/// Exercise 1: walk and print a source chain.
pub mod ex1 {
    use std::error::Error;

    /// The `Display` text of `e` and of every error in its `source()` chain, outermost first.
    pub fn chain_messages(e: &(dyn Error + 'static)) -> Vec<String> {
        todo!()
    }

    /// The innermost error of the chain (`e` itself if it has no source).
    pub fn root_cause<'a>(e: &'a (dyn Error + 'static)) -> &'a (dyn Error + 'static) {
        todo!()
    }

    /// A multi-line report: `error: <outer>`, then one `caused by: <inner>` line per source.
    pub fn report(e: &(dyn Error + 'static)) -> String {
        todo!()
    }
}

/// Exercise 2: an opaque error type with a `kind()` accessor.
pub mod ex2 {
    use std::error::Error;
    use std::fmt;
    use std::num::ParseIntError;

    /// What went wrong while parsing settings.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum ConfigErrorKind {
        /// A line is not `key = value`, or the key is empty.
        Syntax,
        /// The value is not a `u32`.
        BadValue,
        /// The key appeared earlier in the text.
        Duplicate,
    }

    /// The opaque error: callers use the accessors, never the fields.
    #[derive(Debug)]
    pub struct ConfigError {
        inner: Box<Inner>,
    }

    #[derive(Debug)]
    struct Inner {
        kind: ConfigErrorKind,
        line: usize,
        key: Option<String>,
        source: Option<ParseIntError>,
    }

    impl ConfigError {
        fn new(
            kind: ConfigErrorKind,
            line: usize,
            key: Option<&str>,
            source: Option<ParseIntError>,
        ) -> Self {
            ConfigError {
                inner: Box::new(Inner {
                    kind,
                    line,
                    key: key.map(str::to_string),
                    source,
                }),
            }
        }

        /// What went wrong.
        pub fn kind(&self) -> ConfigErrorKind {
            todo!()
        }

        /// The 1-based line number of the bad line.
        pub fn line(&self) -> usize {
            todo!()
        }

        /// The key, for `BadValue` and `Duplicate`; `None` for `Syntax`.
        pub fn key(&self) -> Option<&str> {
            todo!()
        }
    }

    /// ``line 3: expected `key = value` ``, ``line 2: bad value for `port` ``,
    /// ``line 4: duplicate key `port` ``.
    impl fmt::Display for ConfigError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            todo!()
        }
    }

    /// `source()` is the `ParseIntError` for `BadValue`, `None` otherwise.
    impl Error for ConfigError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            todo!()
        }
    }

    /// Parses `key = value` lines. Blank lines and lines starting with `#` are skipped.
    /// Keys and values are trimmed. Returns the pairs in order.
    pub fn parse_settings(text: &str) -> Result<Vec<(String, u32)>, ConfigError> {
        todo!()
    }
}

/// Exercise 3: a context wrapper that keeps the inner error's type.
pub mod ex3 {
    use std::error::Error;
    use std::fmt;

    /// An error of type `E` plus a message saying what was being done.
    #[derive(Debug)]
    pub struct WithContext<E> {
        context: String,
        source: E,
    }

    impl<E> WithContext<E> {
        /// The context message.
        pub fn context(&self) -> &str {
            todo!()
        }

        /// The wrapped error, still with its concrete type.
        pub fn inner(&self) -> &E {
            todo!()
        }

        /// Unwraps the inner error.
        pub fn into_inner(self) -> E {
            todo!()
        }
    }

    /// Displays only the context message: the inner error is the `source()`.
    impl<E> fmt::Display for WithContext<E> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            todo!()
        }
    }

    impl<E: Error + 'static> Error for WithContext<E> {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            todo!()
        }
    }

    /// Adds context to any `Result`, keeping the error type in the signature.
    pub trait ResultExt<T, E> {
        /// Wraps an `Err` in `WithContext` with the given message.
        fn context(self, msg: impl Into<String>) -> Result<T, WithContext<E>>;
        /// Like `context`, but builds the message only on the error path.
        fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, WithContext<E>>;
    }

    impl<T, E> ResultExt<T, E> for Result<T, E> {
        fn context(self, msg: impl Into<String>) -> Result<T, WithContext<E>> {
            todo!()
        }

        fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, WithContext<E>> {
            todo!()
        }
    }
}

/// Exercise 4: a validator that reports every problem at once.
pub mod ex4 {
    use std::error::Error;
    use std::fmt;

    /// Raw form input, as typed by a user.
    pub struct SignupForm<'a> {
        pub username: &'a str,
        pub age: &'a str,
        pub email: &'a str,
        pub password: &'a str,
    }

    /// A validated user.
    #[derive(Debug, PartialEq)]
    pub struct User {
        pub username: String,
        pub age: u8,
        pub email: String,
    }

    /// One problem with one field.
    #[derive(Debug, PartialEq)]
    pub struct FieldError {
        pub field: &'static str,
        pub message: &'static str,
    }

    /// Every problem, in field order (username, age, email, password).
    #[derive(Debug, PartialEq)]
    pub struct ValidationErrors(pub Vec<FieldError>);

    /// `1 problem: age: must be at least 13` or
    /// `2 problems: age: must be at least 13; email: must look like name@domain`.
    impl fmt::Display for ValidationErrors {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            todo!()
        }
    }

    impl Error for ValidationErrors {}

    /// Runs every check and returns either the user or all the problems.
    /// Each field reports at most one problem: the first rule it breaks.
    ///
    /// - username: `must be 3 to 16 characters`, then
    ///   `may only contain letters, digits and _` (ASCII letters and digits)
    /// - age (trimmed): `must be a whole number` (must parse as `u8`), then `must be at least 13`
    /// - email: `must look like name@domain` (exactly one `@`, text on both sides)
    /// - password: `must be at least 8 characters`, then `must contain a digit`
    pub fn validate(form: &SignupForm) -> Result<User, ValidationErrors> {
        todo!()
    }
}

/// Exercise 5: mapping errors to exit codes and HTTP statuses.
pub mod ex5 {
    use std::error::Error;
    use std::fmt;
    use std::io;
    use std::process::{ExitCode, Termination};

    /// Everything the `sum` command can fail with.
    #[derive(Debug)]
    pub enum CliError {
        /// Wrong arguments; the message says what was expected.
        Usage(String),
        /// The input file does not exist.
        NotFound(String),
        /// A line of the file is not an integer.
        Data { line: usize, text: String },
        /// Any other I/O failure.
        Io(io::Error),
    }

    /// `usage: sum <file>`, `no such file: data.txt`, ``line 3: `x` is not a number``, `I/O error`.
    impl fmt::Display for CliError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            todo!()
        }
    }

    /// `source()` is the `io::Error` for `Io`, `None` otherwise.
    impl Error for CliError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            todo!()
        }
    }

    impl CliError {
        /// sysexits.h codes: 64 usage, 66 no input, 65 data error, 74 I/O error.
        pub fn exit_code(&self) -> u8 {
            todo!()
        }

        /// The HTTP status if the same command ran behind a web endpoint:
        /// 400 usage, 404 not found, 422 data error, 500 I/O error.
        pub fn http_status(&self) -> u16 {
            todo!()
        }
    }

    /// `run(&["sum", path])` reads the file and adds up its lines (blank lines are skipped).
    /// Any other arguments give `Usage("sum <file>")`. A missing file gives `NotFound(path)`,
    /// other I/O errors give `Io`, and the first bad line gives `Data` (1-based line, trimmed text).
    pub fn run(args: &[&str]) -> Result<i64, CliError> {
        todo!()
    }

    /// What `main` returns: success, or an error turned into an exit code.
    pub struct Outcome(pub Result<i64, CliError>);

    /// On `Ok(total)`: print the total to stdout, exit with success.
    /// On `Err(e)`: print `error: {e}` to stderr, exit with `e.exit_code()`.
    impl Termination for Outcome {
        fn report(self) -> ExitCode {
            todo!()
        }
    }
}
