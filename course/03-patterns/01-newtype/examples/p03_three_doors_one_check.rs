// Primer: Before the exercises

use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Even(u32);

impl FromStr for Even {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let n: u32 = s.parse().map_err(|_| format!("not a number: {s:?}"))?;
        if n % 2 == 0 { Ok(Even(n)) } else { Err(format!("{n} is odd")) }
    }
}

// `&str` in an impl header has an elided lifetime: impl<'a> TryFrom<&'a str>.
impl TryFrom<&str> for Even {
    type Error = String;
    fn try_from(s: &str) -> Result<Self, String> {
        s.parse() // delegate: one validator, several entry points
    }
}

fn main() {
    println!("{:?}", "42".parse::<Even>()); // Ok(Even(42))
    println!("{:?}", Even::try_from("7")); // Err("7 is odd")
    let e: Result<Even, _> = "x".try_into();
    println!("{e:?}"); // Err("not a number: \"x\"")
}

// expect-stdout:
// Ok(Even(42))
// Err("7 is odd")
// Err("not a number: \"x\"")
