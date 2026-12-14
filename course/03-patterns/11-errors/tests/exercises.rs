//! Tests for the error handling patterns lesson exercises.
//! `cargo test -p patterns-11-errors` runs them against your `src/exercises.rs`;
//! add `--features solutions` to run them against `src/solutions.rs`.

use std::error::Error;
use std::fmt;

/// A test error: a message and an optional cause.
#[derive(Debug)]
struct Layer {
    msg: &'static str,
    source: Option<Box<dyn Error + Send + Sync + 'static>>,
}

impl fmt::Display for Layer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.msg)
    }
}

impl Error for Layer {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source.as_deref().map(|e| e as &(dyn Error + 'static))
    }
}

fn three_layers() -> Layer {
    Layer {
        msg: "starting server",
        source: Some(Box::new(Layer {
            msg: "loading `app.toml`",
            source: Some(Box::new(std::io::Error::from(std::io::ErrorKind::NotFound))),
        })),
    }
}

mod ex1 {
    use super::*;
    use patterns_11_errors::exercises::ex1::{chain_messages, report, root_cause};

    #[test]
    fn chain_of_three() {
        let e = three_layers();
        assert_eq!(
            chain_messages(&e),
            ["starting server", "loading `app.toml`", "entity not found"]
        );
    }

    #[test]
    fn single_error_chain() {
        let e = Layer {
            msg: "alone",
            source: None,
        };
        assert_eq!(chain_messages(&e), ["alone"]);
        assert_eq!(root_cause(&e).to_string(), "alone");
        assert_eq!(report(&e), "error: alone");
    }

    #[test]
    fn root_cause_is_innermost_and_downcastable() {
        let e = three_layers();
        let root = root_cause(&e);
        assert_eq!(root.to_string(), "entity not found");
        let io = root.downcast_ref::<std::io::Error>().expect("an io::Error");
        assert_eq!(io.kind(), std::io::ErrorKind::NotFound);
    }

    #[test]
    fn multi_line_report() {
        let e = three_layers();
        assert_eq!(
            report(&e),
            "error: starting server\ncaused by: loading `app.toml`\ncaused by: entity not found"
        );
    }
}

mod ex2 {
    use super::*;
    use patterns_11_errors::exercises::ex2::{ConfigErrorKind, parse_settings};

    #[test]
    fn parses_good_input() {
        let text = "# server\nport = 8080\n\n  workers=4  \n";
        let got = parse_settings(text).unwrap();
        assert_eq!(
            got,
            [("port".to_string(), 8080), ("workers".to_string(), 4)]
        );
        assert_eq!(parse_settings("").unwrap(), []);
    }

    #[test]
    fn syntax_errors() {
        let e = parse_settings("port = 1\njust words\n").unwrap_err();
        assert_eq!(e.kind(), ConfigErrorKind::Syntax);
        assert_eq!(e.line(), 2);
        assert_eq!(e.key(), None);
        assert_eq!(e.to_string(), "line 2: expected `key = value`");
        assert!(e.source().is_none());
        // The opaque error is one pointer wide.
        assert_eq!(std::mem::size_of_val(&e), std::mem::size_of::<usize>());

        let e = parse_settings("  = 3\n").unwrap_err();
        assert_eq!(e.kind(), ConfigErrorKind::Syntax);
        assert_eq!(e.line(), 1);
    }

    #[test]
    fn bad_value_has_a_source() {
        let e = parse_settings("a = 1\n# note\nport = 80x\n").unwrap_err();
        assert_eq!(e.kind(), ConfigErrorKind::BadValue);
        assert_eq!(e.line(), 3);
        assert_eq!(e.key(), Some("port"));
        assert_eq!(e.to_string(), "line 3: bad value for `port`");
        let src = e.source().expect("a source");
        assert_eq!(src.to_string(), "invalid digit found in string");
        assert!(src.downcast_ref::<std::num::ParseIntError>().is_some());
    }

    #[test]
    fn duplicate_key() {
        let e = parse_settings("port = 1\nworkers = 2\nport = 3\n").unwrap_err();
        assert_eq!(e.kind(), ConfigErrorKind::Duplicate);
        assert_eq!(e.line(), 3);
        assert_eq!(e.key(), Some("port"));
        assert_eq!(e.to_string(), "line 3: duplicate key `port`");
        assert!(e.source().is_none());
    }
}

mod ex3 {
    use super::*;
    use patterns_11_errors::exercises::ex3::{ResultExt, WithContext};
    use std::io;

    fn open(path: &str) -> io::Result<String> {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            path.to_string(),
        ))
    }

    #[test]
    fn keeps_the_inner_type() {
        let r: Result<String, WithContext<io::Error>> =
            open("/etc/shadow").context("reading secrets");
        let e = r.unwrap_err();
        assert_eq!(e.context(), "reading secrets");
        assert_eq!(e.to_string(), "reading secrets");
        // No downcasting needed: the type says it is an io::Error.
        assert_eq!(e.inner().kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(e.into_inner().to_string(), "/etc/shadow");
    }

    #[test]
    fn source_is_the_inner_error() {
        let e = open("x").context(String::from("opening x")).unwrap_err();
        let src = e.source().expect("a source");
        assert_eq!(src.to_string(), "x");
        assert!(src.downcast_ref::<io::Error>().is_some());
    }

    #[test]
    fn ok_passes_through_and_with_context_is_lazy() {
        let ok: Result<u8, io::Error> = Ok(7);
        let got = ok.with_context(|| panic!("must not build the message on Ok"));
        assert_eq!(got.unwrap(), 7);
        let n = 3;
        let e = open("y")
            .with_context(|| format!("attempt {n}"))
            .unwrap_err();
        assert_eq!(e.context(), "attempt 3");
    }

    #[test]
    fn contexts_nest() {
        let e = open("db.sqlite")
            .context("opening the database")
            .context("starting up")
            .unwrap_err();
        let outer: &WithContext<WithContext<io::Error>> = &e;
        assert_eq!(outer.to_string(), "starting up");
        assert_eq!(outer.inner().to_string(), "opening the database");
        assert_eq!(
            outer.inner().inner().kind(),
            io::ErrorKind::PermissionDenied
        );
        let mut chain = Vec::new();
        let mut cur: Option<&(dyn Error + 'static)> = Some(&e);
        while let Some(x) = cur {
            chain.push(x.to_string());
            cur = x.source();
        }
        assert_eq!(chain, ["starting up", "opening the database", "db.sqlite"]);
    }
}

mod ex4 {
    use patterns_11_errors::exercises::ex4::{
        FieldError, SignupForm, User, ValidationErrors, validate,
    };

    fn form<'a>(
        username: &'a str,
        age: &'a str,
        email: &'a str,
        password: &'a str,
    ) -> SignupForm<'a> {
        SignupForm {
            username,
            age,
            email,
            password,
        }
    }

    fn fe(field: &'static str, message: &'static str) -> FieldError {
        FieldError { field, message }
    }

    #[test]
    fn valid_form() {
        let u = validate(&form("ada_99", " 36 ", "ada@example.org", "hunter22")).unwrap();
        assert_eq!(
            u,
            User {
                username: "ada_99".into(),
                age: 36,
                email: "ada@example.org".into(),
            }
        );
    }

    #[test]
    fn reports_every_field_in_order() {
        let e = validate(&form("x", "9", "nope", "short")).unwrap_err();
        assert_eq!(
            e,
            ValidationErrors(vec![
                fe("username", "must be 3 to 16 characters"),
                fe("age", "must be at least 13"),
                fe("email", "must look like name@domain"),
                fe("password", "must be at least 8 characters"),
            ])
        );
    }

    #[test]
    fn second_rules() {
        let e = validate(&form("bad name", "old", "a@b@c", "longenough")).unwrap_err();
        assert_eq!(
            e.0,
            [
                fe("username", "may only contain letters, digits and _"),
                fe("age", "must be a whole number"),
                fe("email", "must look like name@domain"),
                fe("password", "must contain a digit"),
            ]
        );
        let e = validate(&form("okay", "300", "@b", "12345678")).unwrap_err();
        assert_eq!(
            e.0,
            [
                fe("age", "must be a whole number"),
                fe("email", "must look like name@domain"),
            ]
        );
    }

    #[test]
    fn display() {
        let one = validate(&form("okay", "12", "a@b", "12345678")).unwrap_err();
        assert_eq!(one.to_string(), "1 problem: age: must be at least 13");
        let two = validate(&form("okay", "12", "ab", "12345678")).unwrap_err();
        assert_eq!(
            two.to_string(),
            "2 problems: age: must be at least 13; email: must look like name@domain"
        );
    }

    #[test]
    fn it_is_a_std_error() {
        let e = validate(&form("", "", "", "")).unwrap_err();
        let boxed: Box<dyn std::error::Error> = Box::new(e);
        assert!(boxed.to_string().starts_with("4 problems: username:"));
    }
}

mod ex5 {
    use super::*;
    use patterns_11_errors::exercises::ex5::{CliError, Outcome, run};
    use std::path::PathBuf;
    use std::process::{ExitCode, Termination};

    fn temp_file(name: &str, contents: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("patterns-11-errors-{}-{name}", std::process::id()));
        std::fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn codes_and_statuses() {
        let cases = [
            (CliError::Usage("sum <file>".into()), 64, 400),
            (CliError::NotFound("a.txt".into()), 66, 404),
            (
                CliError::Data {
                    line: 2,
                    text: "x".into(),
                },
                65,
                422,
            ),
            (CliError::Io(std::io::Error::other("boom")), 74, 500),
        ];
        for (e, code, status) in cases {
            assert_eq!(e.exit_code(), code, "{e:?}");
            assert_eq!(e.http_status(), status, "{e:?}");
        }
    }

    #[test]
    fn display_and_source() {
        assert_eq!(
            CliError::Usage("sum <file>".into()).to_string(),
            "usage: sum <file>"
        );
        assert_eq!(
            CliError::NotFound("data.txt".into()).to_string(),
            "no such file: data.txt"
        );
        let data = CliError::Data {
            line: 3,
            text: "x".into(),
        };
        assert_eq!(data.to_string(), "line 3: `x` is not a number");
        assert!(data.source().is_none());
        let io = CliError::Io(std::io::Error::other("disk on fire"));
        assert_eq!(io.to_string(), "I/O error");
        assert_eq!(io.source().unwrap().to_string(), "disk on fire");
    }

    #[test]
    fn run_sums_a_file() {
        let p = temp_file("good.txt", "10\n\n -3 \n25\n");
        assert_eq!(run(&["sum", p.to_str().unwrap()]).unwrap(), 32);
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn run_errors() {
        assert!(matches!(run(&[]), Err(CliError::Usage(m)) if m == "sum <file>"));
        assert!(matches!(run(&["add", "x"]), Err(CliError::Usage(_))));
        assert!(matches!(run(&["sum", "a", "b"]), Err(CliError::Usage(_))));

        let missing = "/definitely/not/here/patterns-11-errors.txt";
        assert!(matches!(run(&["sum", missing]), Err(CliError::NotFound(p)) if p == missing));

        let p = temp_file("bad.txt", "1\n2\n  x7 \n");
        match run(&["sum", p.to_str().unwrap()]) {
            Err(CliError::Data { line, text }) => {
                assert_eq!(line, 3);
                assert_eq!(text, "x7");
            }
            other => panic!("expected a data error, got {other:?}"),
        }
        std::fs::remove_file(p).unwrap();

        // Reading a directory as a file is an I/O error other than NotFound.
        let dir = std::env::temp_dir();
        assert!(matches!(
            run(&["sum", dir.to_str().unwrap()]),
            Err(CliError::Io(_))
        ));
    }

    #[test]
    fn outcome_reports_exit_codes() {
        assert_eq!(Outcome(Ok(5)).report(), ExitCode::SUCCESS);
        assert_eq!(
            Outcome(Err(CliError::NotFound("a".into()))).report(),
            ExitCode::from(66)
        );
        assert_eq!(
            Outcome(Err(CliError::Usage("sum <file>".into()))).report(),
            ExitCode::from(64)
        );
    }
}
