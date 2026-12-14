//! Reference solutions for the error handling patterns lesson.
//!
//! `cargo test -p patterns-11-errors --features solutions` runs the tests against this file.

/// Exercise 1: walk and print a source chain.
pub mod ex1 {
    use std::error::Error;

    /// The `Display` text of `e` and of every error in its `source()` chain, outermost first.
    pub fn chain_messages(e: &(dyn Error + 'static)) -> Vec<String> {
        std::iter::successors(Some(e), |&e| e.source())
            .map(|e| e.to_string())
            .collect()
    }

    /// The innermost error of the chain (`e` itself if it has no source).
    pub fn root_cause<'a>(e: &'a (dyn Error + 'static)) -> &'a (dyn Error + 'static) {
        let mut cur = e;
        while let Some(next) = cur.source() {
            cur = next;
        }
        cur
    }

    /// A multi-line report: `error: <outer>`, then one `caused by: <inner>` line per source.
    pub fn report(e: &(dyn Error + 'static)) -> String {
        let mut out = String::new();
        for (i, msg) in chain_messages(e).iter().enumerate() {
            if i == 0 {
                out += "error: ";
            } else {
                out += "\ncaused by: ";
            }
            out += msg;
        }
        out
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
            self.inner.kind
        }

        /// The 1-based line number of the bad line.
        pub fn line(&self) -> usize {
            self.inner.line
        }

        /// The key, for `BadValue` and `Duplicate`; `None` for `Syntax`.
        pub fn key(&self) -> Option<&str> {
            self.inner.key.as_deref()
        }
    }

    impl fmt::Display for ConfigError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let key = self.inner.key.as_deref().unwrap_or("");
            match self.inner.kind {
                ConfigErrorKind::Syntax => {
                    write!(f, "line {}: expected `key = value`", self.inner.line)
                }
                ConfigErrorKind::BadValue => {
                    write!(f, "line {}: bad value for `{key}`", self.inner.line)
                }
                ConfigErrorKind::Duplicate => {
                    write!(f, "line {}: duplicate key `{key}`", self.inner.line)
                }
            }
        }
    }

    impl Error for ConfigError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            self.inner
                .source
                .as_ref()
                .map(|e| e as &(dyn Error + 'static))
        }
    }

    /// Parses `key = value` lines. Blank lines and lines starting with `#` are skipped.
    /// Keys and values are trimmed. Returns the pairs in order.
    pub fn parse_settings(text: &str) -> Result<Vec<(String, u32)>, ConfigError> {
        let mut out: Vec<(String, u32)> = Vec::new();
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((key, value)) = trimmed.split_once('=') else {
                return Err(ConfigError::new(ConfigErrorKind::Syntax, line, None, None));
            };
            let (key, value) = (key.trim(), value.trim());
            if key.is_empty() {
                return Err(ConfigError::new(ConfigErrorKind::Syntax, line, None, None));
            }
            if out.iter().any(|(k, _)| k == key) {
                return Err(ConfigError::new(
                    ConfigErrorKind::Duplicate,
                    line,
                    Some(key),
                    None,
                ));
            }
            let n = value.parse::<u32>().map_err(|e| {
                ConfigError::new(ConfigErrorKind::BadValue, line, Some(key), Some(e))
            })?;
            out.push((key.to_string(), n));
        }
        Ok(out)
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
            &self.context
        }

        /// The wrapped error, still with its concrete type.
        pub fn inner(&self) -> &E {
            &self.source
        }

        /// Unwraps the inner error.
        pub fn into_inner(self) -> E {
            self.source
        }
    }

    impl<E> fmt::Display for WithContext<E> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.context)
        }
    }

    impl<E: Error + 'static> Error for WithContext<E> {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(&self.source)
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
            self.map_err(|source| WithContext {
                context: msg.into(),
                source,
            })
        }

        fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, WithContext<E>> {
            self.map_err(|source| WithContext {
                context: f(),
                source,
            })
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

    impl fmt::Display for ValidationErrors {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let n = self.0.len();
            write!(f, "{n} problem{}", if n == 1 { "" } else { "s" })?;
            for (i, e) in self.0.iter().enumerate() {
                let sep = if i == 0 { ": " } else { "; " };
                write!(f, "{sep}{}: {}", e.field, e.message)?;
            }
            Ok(())
        }
    }

    impl Error for ValidationErrors {}

    fn check_username(s: &str) -> Result<(), &'static str> {
        if !(3..=16).contains(&s.chars().count()) {
            return Err("must be 3 to 16 characters");
        }
        if !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err("may only contain letters, digits and _");
        }
        Ok(())
    }

    fn check_age(s: &str) -> Result<u8, &'static str> {
        let age: u8 = s.trim().parse().map_err(|_| "must be a whole number")?;
        if age < 13 {
            return Err("must be at least 13");
        }
        Ok(age)
    }

    fn check_email(s: &str) -> Result<(), &'static str> {
        match s.split_once('@') {
            Some((name, domain))
                if !name.is_empty() && !domain.is_empty() && !domain.contains('@') =>
            {
                Ok(())
            }
            _ => Err("must look like name@domain"),
        }
    }

    fn check_password(s: &str) -> Result<(), &'static str> {
        if s.chars().count() < 8 {
            return Err("must be at least 8 characters");
        }
        if !s.chars().any(|c| c.is_ascii_digit()) {
            return Err("must contain a digit");
        }
        Ok(())
    }

    /// Runs every check and returns either the user or all the problems.
    pub fn validate(form: &SignupForm) -> Result<User, ValidationErrors> {
        let mut errors = Vec::new();
        let mut note = |field: &'static str, r: Result<(), &'static str>| {
            if let Err(message) = r {
                errors.push(FieldError { field, message });
            }
        };
        note("username", check_username(form.username));
        let age = check_age(form.age);
        note("age", age.map(|_| ()));
        note("email", check_email(form.email));
        note("password", check_password(form.password));

        match age {
            Ok(age) if errors.is_empty() => Ok(User {
                username: form.username.to_string(),
                age,
                email: form.email.to_string(),
            }),
            _ => Err(ValidationErrors(errors)),
        }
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

    impl fmt::Display for CliError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                CliError::Usage(msg) => write!(f, "usage: {msg}"),
                CliError::NotFound(path) => write!(f, "no such file: {path}"),
                CliError::Data { line, text } => write!(f, "line {line}: `{text}` is not a number"),
                CliError::Io(_) => f.write_str("I/O error"),
            }
        }
    }

    impl Error for CliError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            match self {
                CliError::Io(e) => Some(e),
                _ => None,
            }
        }
    }

    impl CliError {
        /// sysexits.h codes: 64 usage, 66 no input, 65 data error, 74 I/O error.
        pub fn exit_code(&self) -> u8 {
            match self {
                CliError::Usage(_) => 64,
                CliError::NotFound(_) => 66,
                CliError::Data { .. } => 65,
                CliError::Io(_) => 74,
            }
        }

        /// The HTTP status if the same command ran behind a web endpoint.
        pub fn http_status(&self) -> u16 {
            match self {
                CliError::Usage(_) => 400,
                CliError::NotFound(_) => 404,
                CliError::Data { .. } => 422,
                CliError::Io(_) => 500,
            }
        }
    }

    /// `run(&["sum", path])` reads the file and adds up its lines (blank lines are skipped).
    pub fn run(args: &[&str]) -> Result<i64, CliError> {
        let ["sum", path] = args else {
            return Err(CliError::Usage("sum <file>".to_string()));
        };
        let text = std::fs::read_to_string(path).map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => CliError::NotFound(path.to_string()),
            _ => CliError::Io(e),
        })?;
        let mut total = 0i64;
        for (i, raw) in text.lines().enumerate() {
            let t = raw.trim();
            if t.is_empty() {
                continue;
            }
            total += t.parse::<i64>().map_err(|_| CliError::Data {
                line: i + 1,
                text: t.to_string(),
            })?;
        }
        Ok(total)
    }

    /// What `main` returns: success, or an error turned into an exit code.
    pub struct Outcome(pub Result<i64, CliError>);

    impl Termination for Outcome {
        fn report(self) -> ExitCode {
            match self.0 {
                Ok(total) => {
                    println!("{total}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(e.exit_code())
                }
            }
        }
    }
}
