// Lesson section 4: Invariants: parse, don't validate

mod email {
    use std::fmt;

    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Email(String); // private field: the only way in is `parse`

    #[derive(Debug, PartialEq)]
    pub enum EmailError {
        Empty,
        MissingAt,
        BadDomain,
    }

    impl Email {
        pub fn parse(raw: &str) -> Result<Email, EmailError> {
            let s = raw.trim();
            if s.is_empty() {
                return Err(EmailError::Empty);
            }
            let (local, domain) = s.split_once('@').ok_or(EmailError::MissingAt)?;
            if local.is_empty() {
                return Err(EmailError::MissingAt);
            }
            if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
                return Err(EmailError::BadDomain);
            }
            // Normalise once, here; every holder of an Email benefits.
            Ok(Email(format!("{local}@{}", domain.to_ascii_lowercase())))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }

        pub fn domain(&self) -> &str {
            // Cannot fail: every Email contains '@' by construction.
            self.0.split_once('@').expect("invariant: contains '@'").1
        }

        pub fn into_inner(self) -> String {
            self.0
        }
    }

    impl TryFrom<&str> for Email {
        type Error = EmailError;
        fn try_from(s: &str) -> Result<Self, Self::Error> {
            Email::parse(s)
        }
    }

    impl fmt::Display for Email {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.0)
        }
    }
}

use email::{Email, EmailError};

// No Result, no re-checking: the type is the proof.
fn send_welcome(to: &Email) -> String {
    format!("welcome mail to {to} (domain {})", to.domain())
}

fn main() {
    let ok = Email::parse("  Ada@Example.COM ").unwrap();
    println!("{}", send_welcome(&ok)); // welcome mail to Ada@example.com (domain example.com)
    println!("{:?}", Email::try_from("ada.example.com")); // Err(MissingAt)
    assert_eq!(Email::parse("a@b"), Err(EmailError::BadDomain));
    assert_eq!(ok.as_str(), "Ada@example.com");
    assert_eq!(ok.into_inner(), "Ada@example.com");
}

// expect-stdout:
// welcome mail to Ada@example.com (domain example.com)
// Err(MissingAt)
