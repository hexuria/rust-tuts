// Lesson section 5: Boilerplate and delegation

use std::borrow::Borrow;
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Username(String); // invariant: 3..=16 of [a-z0-9_]

#[derive(Debug, PartialEq)]
pub struct InvalidUsername;

impl FromStr for Username {
    type Err = InvalidUsername;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let ok = (3..=16).contains(&s.len())
            && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        if ok { Ok(Username(s.to_owned())) } else { Err(InvalidUsername) }
    }
}

impl AsRef<str> for Username {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

// Sound: the derived Eq/Hash/Ord of a one-field struct agree with String's,
// which agree with str's.
impl Borrow<str> for Username {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Username {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<Username> for String {
    fn from(u: Username) -> String {
        u.0
    }
}

fn shout(s: impl AsRef<str>) -> String {
    s.as_ref().to_uppercase()
}

fn main() {
    let alice: Username = "alice".parse().unwrap();
    let mut karma: HashMap<Username, u32> = HashMap::new();
    karma.insert(alice.clone(), 10);

    // Borrow<str> lets the map be queried with a plain &str: no allocation.
    println!("{:?}", karma.get("alice")); // Some(10)
    println!("{}", shout(&alice)); // ALICE
    println!("{:?}", "Alice!".parse::<Username>()); // Err(InvalidUsername)

    let raw: String = alice.into();
    assert_eq!(raw, "alice");
}

// expect-stdout:
// Some(10)
// ALICE
// Err(InvalidUsername)
